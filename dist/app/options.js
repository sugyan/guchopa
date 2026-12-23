// src/app/options.ts
/** The size the form starts with where an engine offers it. */
var FAVOURITE_SIZE = 6;
/** The difficulties, easiest first. */
var TIERS = [
	"easy",
	"medium",
	"hard",
	"expert",
	"master"
];
/**
* The difficulty to settle on among those that a size and a style offer:
* the wanted one or else the hardest one below it, and the easiest one
* where none is below it or none is wanted. `null` wants any difficulty,
* and only then is the answer `null`.
*/
function settledDifficulty(offered, wanted) {
	if (wanted === null) return null;
	const tiers = TIERS.filter((tier) => offered.includes(tier));
	const level = wanted === void 0 ? 0 : TIERS.indexOf(wanted);
	return tiers.findLast((tier) => TIERS.indexOf(tier) <= level) ?? tiers[0] ?? null;
}
/**
* What an engine can be asked for: its games without the styles that list
* no difficulty, the sizes that are left without a style and the games that
* are left without a size.
*/
function offered(info) {
	return info.games.map((game) => ({
		rules: game.rules,
		sizes: game.sizes.map(({ size, styles }) => ({
			size,
			styles: styles.filter((style) => style.difficulties.length > 0)
		})).filter(({ styles }) => styles.length > 0)
	})).filter(({ sizes }) => sizes.length > 0);
}
/**
* The settings that an engine offers and that come closest to the wanted
* ones, with the choices next to them. A wanted game or style that is not
* offered gives way to the first one, a size to the nearest one, and a
* difficulty to the hardest one below it, or to the easiest one where the
* size and the style offer none below it.
*
* Where no difficulty is named, which is how the form starts, the easiest
* one is taken. Any difficulty is a wish of its own, `null`, and never takes
* the place of another one: a generator can choose a puzzle with more care
* when it knows that it is to be an easy one, and a puzzle of any difficulty
* that turns out to be easy has had no such care.
*
* Returns `null` when the engine offers nothing.
*/
function settle(info, wanted) {
	const games = offered(info);
	const game = games.find(({ rules }) => rules.hands === wanted.hands) ?? games[0];
	if (game === void 0) return null;
	const target = wanted.size ?? FAVOURITE_SIZE;
	const [size] = game.sizes.toSorted((a, b) => Math.abs(a.size - target) - Math.abs(b.size - target));
	if (size === void 0) return null;
	const style = size.styles.find((item) => item.style === (wanted.style ?? "mixed")) ?? size.styles[0];
	if (style === void 0) return null;
	const difficulty = settledDifficulty(style.difficulties, wanted.difficulty);
	return {
		settings: {
			hands: game.rules.hands,
			size: size.size,
			style: style.style,
			difficulty
		},
		options: {
			games: games.map(({ rules }) => rules.hands),
			sizes: game.sizes.map((item) => item.size),
			styles: size.styles.map((item) => item.style),
			difficulties: [...style.difficulties]
		}
	};
}
/** The settings that a request stands for: one without a difficulty asks for any. */
function settingsOf(request) {
	return {
		hands: request.rules.hands,
		size: request.size,
		style: request.style ?? "mixed",
		difficulty: request.difficulty ?? null
	};
}
/** The request for a puzzle with the given settings and seed. */
function requestFor(settings, seed) {
	return {
		rules: { hands: settings.hands },
		size: settings.size,
		seed,
		...settings.difficulty === null ? {} : { difficulty: settings.difficulty },
		style: settings.style
	};
}
/**
* The request that an engine offers and that comes closest to the given
* one. That is the request itself, the very object, when the engine offers
* its game, its size, its style and its difficulty. Otherwise it is the
* request for the settings that `settle` finds, with the same seed, so a
* request that names the seed of one puzzle leads to one puzzle again.
* Returns `null` when the engine offers nothing.
*/
function nearestRequest(info, request) {
	const wanted = settingsOf(request);
	const settled = settle(info, wanted);
	if (settled === null) return null;
	const { settings } = settled;
	return settings.hands === wanted.hands && settings.size === wanted.size && settings.style === wanted.style && settings.difficulty === wanted.difficulty ? request : requestFor(settings, request.seed);
}
export { nearestRequest, requestFor, settingsOf, settle };
