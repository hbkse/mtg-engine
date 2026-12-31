//! Human-readable descriptions of the engine's values, for labels a client
//! shows where the card gives no oracle text: filters ("untapped Elf
//! permanent you control"), target specs, costs, abilities and effects in a
//! few words. A best effort for display, never read by the rules.
//!
//! Every word is a message of the catalog (`i18n`, `en/describe.ftl`). A
//! filter is built from the inside out: its noun, then each modifier as a
//! message wrapped around what's inside; `$count` (1 or 2) picks plural forms.

use std::cell::Cell;

use crate::ability::{
    Ability, ActivatedAbility, Cost, Keyword, KeywordAbility, Restriction, StaticAbility,
};
use crate::card::{CardType, Supertype};
use crate::effect::{
    Amount, DamageTo, DoorChange, Effect, EntersAttachedTo, ManaProduce, Objects, PlayerRef,
};
use crate::i18n::{self, Arg, tr};
use crate::mana::ManaType;
use crate::object::CounterKind;
use crate::state::GameState;
use crate::target::{
    ControllerFilter, FilterZone, ObjectFilter, Predicate, SharedQuality, TargetFilter, TargetSpec,
    Together,
};

/// The label of an option that copies a card by its name (rule 707.13).
pub fn describe_card_option(state: &GameState, e: &Effect) -> Option<String> {
    let Effect::CastCopyOfCard { card } = e else {
        return None;
    };
    let name = &state.card_table.get(card)?.name;
    Some(tr!("option-copy-card", card = Arg::name(name)))
}

/// The plural-form count of a phrase: 1 for one object, 2 for several.
fn count(plural: bool) -> u32 {
    if plural { 2 } else { 1 }
}

/// A keyword ability's name inside a phrase ("flying", "double strike").
pub fn keyword_name(k: &Keyword) -> String {
    match k {
        Keyword::Deathtouch => tr!("keyword-deathtouch"),
        Keyword::Defender => tr!("keyword-defender"),
        Keyword::DoubleStrike => tr!("keyword-double-strike"),
        Keyword::FirstStrike => tr!("keyword-first-strike"),
        Keyword::Flash => tr!("keyword-flash"),
        Keyword::Flying => tr!("keyword-flying"),
        Keyword::Haste => tr!("keyword-haste"),
        Keyword::Hexproof => tr!("keyword-hexproof"),
        Keyword::Indestructible => tr!("keyword-indestructible"),
        Keyword::Lifelink => tr!("keyword-lifelink"),
        Keyword::Menace => tr!("keyword-menace"),
        Keyword::Reach => tr!("keyword-reach"),
        Keyword::Trample => tr!("keyword-trample"),
        Keyword::TrampleOverPlaneswalkers => tr!("keyword-trample-over-planeswalkers"),
        Keyword::Vigilance => tr!("keyword-vigilance"),
        Keyword::Changeling => tr!("keyword-changeling"),
        Keyword::Shroud => tr!("keyword-shroud"),
        Keyword::Intimidate => tr!("keyword-intimidate"),
        Keyword::Fear => tr!("keyword-fear"),
        Keyword::Wither => tr!("keyword-wither"),
        Keyword::Infect => tr!("keyword-infect"),
        Keyword::Convoke => tr!("keyword-convoke"),
        Keyword::Delve => tr!("keyword-delve"),
        Keyword::Improvise => tr!("keyword-improvise"),
        Keyword::Assist => tr!("keyword-assist"),
        Keyword::Plainswalk => tr!("keyword-plainswalk"),
        Keyword::Islandwalk => tr!("keyword-islandwalk"),
        Keyword::Swampwalk => tr!("keyword-swampwalk"),
        Keyword::Mountainwalk => tr!("keyword-mountainwalk"),
        Keyword::Forestwalk => tr!("keyword-forestwalk"),
        Keyword::SplitSecond => tr!("keyword-split-second"),
        Keyword::Epic => tr!("keyword-epic"),
        Keyword::Paradigm => tr!("keyword-paradigm"),
        Keyword::Phasing => tr!("keyword-phasing"),
        Keyword::Decayed => tr!("keyword-decayed"),
        Keyword::Daybound => tr!("keyword-daybound"),
        Keyword::Nightbound => tr!("keyword-nightbound"),
        Keyword::StartYourEngines => tr!("keyword-start-your-engines"),
        Keyword::Compleated => tr!("keyword-compleated"),
        Keyword::Rebound => tr!("keyword-rebound"),
        Keyword::JumpStart => tr!("keyword-jump-start"),
        Keyword::Aftermath => tr!("keyword-aftermath"),
        Keyword::Enlist => tr!("keyword-enlist"),
        Keyword::ReadAhead => tr!("keyword-read-ahead"),
        Keyword::Devoid => tr!("keyword-devoid"),
        Keyword::Fuse => tr!("keyword-fuse"),
        Keyword::Cipher => tr!("keyword-cipher"),
        Keyword::Shadow => tr!("keyword-shadow"),
        Keyword::Horsemanship => tr!("keyword-horsemanship"),
        Keyword::Banding => tr!("keyword-banding"),
        Keyword::Partner => tr!("keyword-partner"),
        Keyword::ChooseABackground => tr!("keyword-choose-a-background"),
        Keyword::DoctorsCompanion => tr!("keyword-doctors-companion"),
    }
}

/// The same for the keyword abilities a filter asks for by `KeywordAbility`
/// ("disguise", "level up").
fn keyword_ability_name(k: KeywordAbility) -> String {
    match k {
        KeywordAbility::Flashback => tr!("keyword-flashback"),
        KeywordAbility::Warp => tr!("keyword-warp"),
        KeywordAbility::Disguise => tr!("keyword-disguise"),
        KeywordAbility::Unearth => tr!("keyword-unearth"),
        KeywordAbility::Encore => tr!("keyword-encore"),
        KeywordAbility::Foretell => tr!("keyword-foretell"),
        KeywordAbility::Disturb => tr!("keyword-disturb"),
        KeywordAbility::Evoke => tr!("keyword-evoke"),
        KeywordAbility::Mutate => tr!("keyword-mutate"),
        KeywordAbility::Kicker => tr!("keyword-kicker"),
        KeywordAbility::Cascade => tr!("keyword-cascade"),
        KeywordAbility::Skulk => tr!("keyword-skulk"),
        KeywordAbility::Escape => tr!("keyword-escape"),
        KeywordAbility::Cycling => tr!("keyword-cycling"),
        KeywordAbility::Equip => tr!("keyword-equip"),
        KeywordAbility::Embalm => tr!("keyword-embalm"),
        KeywordAbility::Eternalize => tr!("keyword-eternalize"),
        KeywordAbility::Awaken => tr!("keyword-awaken"),
        KeywordAbility::Soulbond => tr!("keyword-soulbond"),
        KeywordAbility::Suspend => tr!("keyword-suspend"),
        KeywordAbility::UmbraArmor => tr!("keyword-umbra-armor"),
        KeywordAbility::Flanking => tr!("keyword-flanking"),
        KeywordAbility::Rampage => tr!("keyword-rampage"),
        KeywordAbility::Morph => tr!("keyword-morph"),
        KeywordAbility::Frenzy => tr!("keyword-frenzy"),
        KeywordAbility::Poisonous => tr!("keyword-poisonous"),
        KeywordAbility::Absorb => tr!("keyword-absorb"),
        KeywordAbility::Landwalk => tr!("keyword-landwalk"),
        KeywordAbility::BandsWithOther => tr!("keyword-bands-with-other"),
        KeywordAbility::LevelUp => tr!("keyword-level-up"),
        KeywordAbility::Madness => tr!("keyword-madness"),
        KeywordAbility::Fading => tr!("keyword-fading"),
        KeywordAbility::Vanishing => tr!("keyword-vanishing"),
        KeywordAbility::Modular => tr!("keyword-modular"),
        KeywordAbility::CumulativeUpkeep => tr!("keyword-cumulative-upkeep"),
        KeywordAbility::PowerUp => tr!("keyword-power-up"),
        KeywordAbility::Freerunning => tr!("keyword-freerunning"),
        KeywordAbility::Ward => tr!("keyword-ward"),
        KeywordAbility::Protection => tr!("keyword-protection"),
    }
}

/// A card type as a noun, singular or for `count` objects ("creature",
/// "sorceries").
pub fn card_type_name(t: CardType, count: u32) -> String {
    match t {
        CardType::Artifact => tr!("type-artifact", count = count),
        CardType::Battle => tr!("type-battle", count = count),
        CardType::Creature => tr!("type-creature", count = count),
        CardType::Dungeon => tr!("type-dungeon", count = count),
        CardType::Enchantment => tr!("type-enchantment", count = count),
        CardType::Instant => tr!("type-instant", count = count),
        CardType::Kindred => tr!("type-kindred", count = count),
        CardType::Land => tr!("type-land", count = count),
        CardType::Planeswalker => tr!("type-planeswalker", count = count),
        CardType::Sorcery => tr!("type-sorcery", count = count),
    }
}

/// A supertype ("legendary").
pub fn supertype_name(s: Supertype) -> String {
    match s {
        Supertype::Basic => tr!("supertype-basic"),
        Supertype::Legendary => tr!("supertype-legendary"),
        Supertype::World => tr!("supertype-world"),
        Supertype::Snow => tr!("supertype-snow"),
    }
}

/// `n` energy symbols as rules text writes them (rule 107.14: "{E}{E}").
pub(crate) fn energy_symbols(n: u32) -> String {
    "{E}".repeat(n as usize)
}

/// A cost paid as an effect resolves, in words ("Get 5 poison counters").
pub fn describe_resolution_cost(
    cost: &crate::effect::ResolutionCost,
    perform: &dyn Fn(&Effect) -> String,
) -> String {
    if i18n::wordless() {
        return String::new();
    }
    use crate::effect::ResolutionCost as C;
    match cost {
        C::Mana { mana, life: 0 } => tr!("resolution-pay-mana", mana = mana.to_string()),
        C::Mana { mana, life } if mana.symbols.is_empty() => {
            tr!("resolution-pay-life", life = *life)
        }
        C::Mana { mana, life } => tr!(
            "resolution-pay-mana-and-life",
            mana = mana.to_string(),
            life = *life
        ),
        // A computed amount of life or mana is a number by the time it's
        // offered.
        C::Life {
            amount: crate::effect::Amount::Fixed(n),
        } => tr!("resolution-pay-life", life = *n),
        C::Life { .. } => tr!("resolution-pay-some-life"),
        C::Waterbend { mana } => tr!("resolution-waterbend", mana = mana.to_string()),
        C::Discard { count } => tr!("resolution-discard", count = *count),
        C::DiscardAtRandom { count } => tr!("resolution-discard-at-random", count = *count),
        C::Poison { count } => tr!("resolution-poison", count = *count),
        // Rule 107.14: a fixed number is shown as symbols; a computed one
        // is fixed by the time it's offered (`Effect::PayOrElse`).
        C::Energy {
            amount: crate::effect::Amount::Fixed(n),
        } => tr!(
            "resolution-pay-energy",
            energy = energy_symbols((*n).max(0) as u32)
        ),
        C::Energy { .. } => tr!("resolution-pay-some-energy"),
        C::AnyAmountOfEnergy => tr!("resolution-pay-any-amount-of-energy"),
        C::AnyAmountOfLife => tr!("resolution-pay-any-amount-of-life"),
        C::Sacrifice { filter } => tr!("resolution-sacrifice", what = describe_filter_a(filter)),
        C::SacrificeSeveral { filter, count } => tr!(
            "resolution-sacrifice-several",
            count = *count,
            what = describe_filter(filter)
        ),
        C::SacrificeOrDiscard { sacrifice, discard } => tr!(
            "resolution-sacrifice-or-discard",
            sacrifice = describe_filter_a(sacrifice),
            discard = describe_filter_a(discard)
        ),
        C::Behold { filter } => tr!("resolution-behold", what = describe_quality_a(filter)),
        C::ManaAmount {
            amount: crate::effect::Amount::Fixed(n),
        } => tr!("resolution-pay-mana", mana = format!("{{{n}}}")),
        C::ManaAmount { .. } => tr!("resolution-pay-mana-any"),
        C::ManaAnyNumberOfTimes(mana) => tr!(
            "resolution-pay-any-number-of-times",
            mana = mana.to_string()
        ),
        C::AnyAmountOf(color) => tr!(
            "resolution-pay-any-amount-of",
            mana = format!("{{{}}}", color.symbol())
        ),
        C::ManaCostOf { reduced_by: 0, .. } => tr!("resolution-pay-mana-cost"),
        C::ManaCostOf { reduced_by, .. } => tr!(
            "resolution-pay-mana-cost-reduced",
            mana = format!("{{{reduced_by}}}")
        ),
        C::DiscardMatching { filter } => {
            tr!(
                "resolution-discard-matching",
                what = describe_filter_a(filter)
            )
        }
        C::ManaAndExileFromGraveyard { mana, count } if mana.symbols.is_empty() => {
            tr!("resolution-exile-from-graveyard", count = *count)
        }
        C::ManaAndExileFromGraveyard { mana, count } => tr!(
            "resolution-pay-and-exile-from-graveyard",
            mana = mana.to_string(),
            count = *count
        ),
        C::ManaAndSacrifice { mana, filter } => tr!(
            "resolution-pay-and-sacrifice",
            mana = mana.to_string(),
            what = describe_filter_a(filter)
        ),
        // Rule 701.61a.
        C::Forage => tr!("resolution-forage"),
        // Rule 701.59a.
        C::CollectEvidence {
            amount,
            and_exile: None,
        } => tr!(
            "resolution-collect-evidence",
            amount = describe_evidence_amount(amount)
        ),
        C::CollectEvidence { amount, .. } => tr!(
            "resolution-exile-and-collect-evidence",
            amount = describe_evidence_amount(amount)
        ),
        C::OneOf(options) => options
            .iter()
            .map(|cost| describe_resolution_cost(cost, perform))
            .reduce(|first, second| tr!("resolution-either", first = first, second = second))
            .unwrap_or_default(),
        // Rule 702.24a: the cost, once for each.
        C::Times { cost, .. } => tr!(
            "resolution-times",
            cost = describe_resolution_cost(cost, perform)
        ),
        // Rule 118.1: the action.
        C::Perform { effect, .. } => perform(effect),
        // Rule 118.12: every part.
        C::All(parts) => parts
            .iter()
            .map(|cost| describe_resolution_cost(cost, perform))
            .reduce(|first, second| tr!("resolution-both", first = first, second = second))
            .unwrap_or_default(),
    }
}

/// The N of "collect evidence N" (rule 701.59a): the number, or X when
/// it's computed (from the targets, or chosen).
pub(crate) fn describe_evidence_amount(amount: &crate::effect::Amount) -> String {
    match amount {
        crate::effect::Amount::Fixed(n) => n.to_string(),
        _ => "X".into(),
    }
}

/// Rules 709.5f-g: a door to unlock or lock, as the choice of doors offers
/// it ("Unlock Hospital Room"); `None` for any other option.
pub fn describe_door_option(state: &GameState, e: &Effect) -> Option<String> {
    let Effect::ChangeDoor {
        what: Objects::Matching(filter),
        change: DoorChange::Set { door, unlocked },
    } = e
    else {
        return None;
    };
    let room = filter.all.iter().find_map(|p| match p {
        Predicate::ObjectIn(ids) => ids.first().copied(),
        _ => None,
    })?;
    let name = state
        .object(room)?
        .card
        .split
        .as_deref()?
        .half(*door)
        .name
        .clone();
    Some(if *unlocked {
        tr!("option-unlock-door", door = Arg::name(name))
    } else {
        tr!("option-lock-door", door = Arg::name(name))
    })
}

/// One option of a "your choice of" effect: a keyword it grants by name,
/// anything else in its compact form.
pub fn describe_option(e: &Effect) -> String {
    if i18n::wordless() {
        return String::new();
    }
    use crate::state::ContinuousEffectKind as K;
    match e {
        Effect::Continuous {
            kind: K::GainAbility(a),
            ..
        } => match &**a {
            Ability::Keyword(k) => keyword_name(k),
            other => describe_ability(other),
        },
        // "Search [A] and/or [B]" (`Effect::search_and_or`): the zones.
        Effect::ChooseCards { from, .. } => tr!("option-search", zones = zones_of(from)),
        // "Search your library, graveyard, and/or outside the game"
        // (`Effect::search_library_graveyard_and_or_outside_game`): whether
        // the library is searched.
        Effect::SearchLibraryAndOutsideGame {
            library, graveyard, ..
        } => {
            let mut zones = vec![];
            if *library {
                zones.push(tr!("zones-your-library"));
            }
            if *graveyard {
                zones.push(tr!("zones-your-graveyard"));
            }
            zones.push(tr!("zones-outside-the-game"));
            tr!("option-search", zones = comma_list(zones))
        }
        // "You may pay ... [up to N times]": the cost, or nothing.
        Effect::PayOrElse { cost, .. } => describe_resolution_cost(cost, &describe_effect),
        Effect::Sequence(v) if v.is_empty() => tr!("option-nothing"),
        other => short(other),
    }
}

/// Items joined by commas alone ("a, b, c").
pub fn comma_list(items: Vec<String>) -> String {
    items
        .into_iter()
        .rev()
        .reduce(|rest, first| tr!("list-sep", first = first, rest = rest))
        .unwrap_or_default()
}

/// The zones a `CardSource` looks at, in words ("your library and graveyard").
fn zones_of(from: &crate::effect::CardSource) -> String {
    use crate::effect::CardSource as C;
    match from {
        C::Library => tr!("zones-your-library"),
        C::Graveyard => tr!("zones-your-graveyard"),
        C::HandOf(_) => tr!("zones-your-hand"),
        C::HandAndGraveyard => tr!("zones-your-hand-and-graveyard"),
        C::LibraryOf(_) => tr!("zones-their-library"),
        C::GraveyardOf(_) => tr!("zones-their-graveyard"),
        C::PermanentsOf(_) => tr!("zones-their-permanents"),
        C::Matching(filter) => describe_filter_plural(filter),
        C::LastMoved | C::Those(_) => tr!("zones-moved"),
        C::Several(parts) => {
            let names: Vec<String> = parts.iter().map(zones_of).collect();
            match names.split_last() {
                Some((last, first)) if !first.is_empty() => tr!(
                    "zones-and",
                    first = comma_list(first.to_vec()),
                    last = last.clone()
                ),
                _ => names.concat(),
            }
        }
        C::TopOfLibrary(n) | C::TopOfLibraryOf { count: n, .. } => {
            tr!("zones-top-of-library", count = *n)
        }
        C::TopOfLibraryAmount(_) => tr!("zones-top-of-your-library"),
    }
}

/// How a filter is put into words.
#[derive(Clone, Copy, Default)]
struct Phrase {
    plural: bool,
    /// As one of several alternatives ("X or Y"): without a generic noun
    /// ("permanent"), a subtype standing for it ("Vehicles").
    alternative: bool,
    /// Without its zone ("basic land card" for a search of a library).
    without_zone: bool,
    /// Without "untapped" ("Tap an untapped ..." says it already).
    without_untapped: bool,
    /// Without "tapped" ("Untap a tapped ...").
    without_tapped: bool,
}

/// One untapped `f`, with its article: "an untapped creature you control",
/// "another untapped creature".
pub fn an_untapped_filter(f: &ObjectFilter) -> String {
    let (another, words) = filter_phrase(
        f,
        Phrase {
            without_untapped: true,
            ..Phrase::default()
        },
    );
    if another {
        tr!("filter-another-untapped", phrase = words)
    } else {
        tr!("filter-an-untapped", phrase = words)
    }
}

/// "another X" / "other Xs" when `another`.
fn with_another(another: bool, plural: bool, phrase: String) -> String {
    match (another, plural) {
        (false, _) => phrase,
        (true, false) => tr!("filter-another", phrase = phrase),
        (true, true) => tr!("filter-other", phrase = phrase),
    }
}

/// "permanent", "Elf creature you control", "another creature".
pub fn describe_filter(f: &ObjectFilter) -> String {
    if i18n::wordless() {
        return String::new();
    }
    let (another, words) = filter_phrase(f, Phrase::default());
    with_another(another, false, words)
}

/// `f` with an indefinite article, as a cost or choice names one object:
/// "a creature", "an artifact you control", "another creature".
pub fn describe_filter_a(f: &ObjectFilter) -> String {
    if i18n::wordless() {
        return String::new();
    }
    let (another, words) = filter_phrase(f, Phrase::default());
    if another {
        return with_another(true, false, words);
    }
    if determined(f) {
        return words;
    }
    with_article(&words)
}

/// Whether `f`'s words name their object already ("this", "the attached
/// permanent"), taking no article.
fn determined(f: &ObjectFilter) -> bool {
    f.is_itself() || f.is_enchanted_or_equipped()
}

/// `words` naming one object, with an indefinite article in front.
pub fn with_article(words: &str) -> String {
    tr!("article-a", phrase = words)
}

/// `f` in the plural ("creatures you control", "other creatures",
/// "creature cards in graveyards").
pub fn describe_filter_plural(f: &ObjectFilter) -> String {
    if i18n::wordless() {
        return String::new();
    }
    let (another, words) = filter_phrase(
        f,
        Phrase {
            plural: true,
            ..Phrase::default()
        },
    );
    with_another(another, true, words)
}

/// What a cost to discard, or to reveal from the hand, names: `f` without its zone, as cards are
/// discarded only from a hand (rule 701.9a): "a creature card", or
/// "creature cards" when `plural`.
pub(crate) fn describe_discarded(f: &ObjectFilter, plural: bool) -> String {
    let (another, words) = filter_phrase(
        f,
        Phrase {
            plural,
            without_zone: true,
            ..Phrase::default()
        },
    );
    if plural || another {
        with_another(another, plural, words)
    } else {
        with_article(&words)
    }
}

/// The quality `f` names, whatever the zone: "a Dragon", "an artifact"
/// (rule 701.4a, a card in hand or a permanent alike).
pub(crate) fn describe_quality_a(f: &ObjectFilter) -> String {
    describe_qualities(f, 1)
}

/// What protection (rule 702.16a) or hexproof (702.11d) is from: "white",
/// "red and from blue", "artifacts", "Dragons", "everything". `None` when
/// there are no words for all of it.
fn keyword_quality(f: &ObjectFilter) -> Option<String> {
    match f.all.as_slice() {
        [] => return Some(tr!("quality-everything")),
        [Predicate::Multicolored] => return Some(tr!("quality-multicolored")),
        [
            Predicate::ColorCount {
                min: Some(1),
                max: Some(1),
            },
        ] => return Some(tr!("quality-monocolored")),
        [Predicate::Color(colors)] => {
            let colors = colors.iter().rev().map(|c| c.to_string());
            return colors
                .reduce(|rest, first| tr!("quality-and-from", first = first, rest = rest));
        }
        _ => {}
    }
    let phrase = Phrase {
        plural: true,
        without_zone: true,
        alternative: true,
        ..Phrase::default()
    };
    let (another, words, said) = filter_phrase_said(f, phrase);
    said.then(|| with_another(another, true, words))
}

/// `count` of `describe_quality_a`: "2 Elves".
pub(crate) fn describe_qualities(f: &ObjectFilter, count: u32) -> String {
    let plural = count != 1;
    let (another, words) = filter_phrase(
        f,
        Phrase {
            plural,
            without_zone: true,
            alternative: true,
            ..Phrase::default()
        },
    );
    if plural {
        tr!(
            "decision-count-wanted",
            count = count,
            what = with_another(another, true, words)
        )
    } else if another {
        with_another(true, false, words)
    } else {
        with_article(&words)
    }
}

/// How many objects a question asks for, for its words.
#[derive(Clone, Copy, Debug)]
pub(crate) enum HowMany {
    /// "A creature", "2 creatures".
    Exactly(usize),
    /// After "up to": "one creature", "2 creatures".
    UpTo(usize),
    /// "1 to 3 creatures".
    Between(usize, usize),
    /// "Any number of creatures".
    AnyNumber,
    /// After "any number of", or with the number said apart: "creatures".
    Several,
}

/// `n` of what `f` describes ("a creature", "2 other creatures"), without
/// its zone ("2 creature cards") when `without_zone`.
pub(crate) fn describe_counted(f: &ObjectFilter, n: HowMany, without_zone: bool) -> String {
    let plural = !matches!(n, HowMany::Exactly(1) | HowMany::UpTo(1));
    let how = Phrase {
        plural,
        without_zone,
        ..Phrase::default()
    };
    let (another, words) = filter_phrase(f, how);
    match n {
        HowMany::Several => with_another(another, true, words),
        HowMany::AnyNumber => tr!(
            "decision-count-any-number",
            what = with_another(another, true, words)
        ),
        HowMany::Exactly(1) if another => with_another(true, false, words),
        HowMany::Exactly(1) if determined(f) => words,
        HowMany::Exactly(1) => with_article(&words),
        // "Up to one other creature".
        HowMany::UpTo(1) => tr!(
            "decision-count-one",
            what = with_another(another, true, words)
        ),
        HowMany::Exactly(count) | HowMany::UpTo(count) => tr!(
            "decision-count-wanted",
            count = count,
            what = with_another(another, true, words)
        ),
        HowMany::Between(min, max) => tr!(
            "decision-count-range",
            min = min,
            max = max,
            what = with_another(another, true, words)
        ),
    }
}

/// `f` in the plural without "untapped" (see `untapped_filter`).
pub fn untapped_filter_plural(f: &ObjectFilter) -> String {
    let (another, words) = filter_phrase(
        f,
        Phrase {
            plural: true,
            without_untapped: true,
            ..Phrase::default()
        },
    );
    with_another(another, true, words)
}

/// `f` without "tapped", singular or `plural`.
fn tapped_filter(f: &ObjectFilter, plural: bool) -> String {
    let (another, words) = filter_phrase(
        f,
        Phrase {
            plural,
            without_tapped: true,
            ..Phrase::default()
        },
    );
    with_another(another, plural, words)
}

/// A modifier of a filter phrase, applied around what's inside.
enum Modifier {
    Message(&'static str),
    /// One negated `Type` predicate's list: "noncreature, nonland" (each
    /// item said with "non", the Oracle way).
    NonType(Vec<String>),
    /// One negated `Supertype` predicate's list ("nonlegendary").
    NonSupertype(Vec<String>),
    /// One `Supertype` predicate's list: "at least one of" ("legendary").
    Supertype(Vec<String>),
    /// One `Color` predicate's list: "at least one of" ("black or red",
    /// rule 105.2).
    Color(Vec<String>),
    /// "Non[color]" for each color of one negated `Color` predicate
    /// ("nonwhite, nonblue"); all five is "colorless" (rule 105.2c).
    NonColor(Vec<String>),
    /// One `Subtype` predicate's list: "at least one of" ("Elf or
    /// Warrior").
    Subtype(Vec<String>),
    /// "Non-[subtype]" (rule 205.3).
    NonSubtype(Vec<String>),
}

impl Modifier {
    fn apply(&self, noun: String) -> String {
        match self {
            Modifier::Message(key) => i18n::message(key, &[("noun", Arg::Text(noun))]),
            Modifier::NonType(ts) => negated(ts, |t| tr!("non-type", kind = t.clone()), noun),
            Modifier::NonSupertype(ss) => {
                negated(ss, |s| tr!("non-supertype", supertype = s.clone()), noun)
            }
            Modifier::Supertype(s) => tr!("filter-supertype", supertype = or_list(s), noun = noun),
            Modifier::Color(c) => tr!("filter-color", color = or_list(c), noun = noun),
            // Rule 105.2c: an object that is none of the five colors is
            // colorless.
            Modifier::NonColor(c) if c.len() >= 5 => tr!("filter-colorless", noun = noun),
            Modifier::NonColor(c) => negated(c, |c| tr!("non-color", color = c.clone()), noun),
            Modifier::Subtype(s) => tr!(
                "filter-subtype",
                subtype = Arg::Text(or_list(&subtypes_in_words(s))),
                noun = noun
            ),
            Modifier::NonSubtype(s) => negated(
                &subtypes_in_words(s),
                |s| tr!("non-subtype", subtype = Arg::Text(s.clone())),
                noun,
            ),
        }
    }
}

/// A negated list before a noun: each item with its "non" word, joined by
/// commas ("noncreature, nonland permanent"): an object matching none of them.
fn negated(items: &[String], word: impl Fn(&String) -> String, noun: String) -> String {
    let words = comma_list(items.iter().map(word).collect());
    tr!("filter-negated", words = Arg::Text(words), noun = noun)
}

/// Subtypes, as shown.
fn subtypes_in_words(subtypes: &[String]) -> Vec<String> {
    subtypes.iter().map(|s| i18n::subtype(s)).collect()
}

/// `f`'s words, as `how` says, without "another" (returned apart: it reads
/// "another target creature" but "other target creatures").
fn filter_phrase(f: &ObjectFilter, how: Phrase) -> (bool, String) {
    let (another, words, _) = filter_phrase_said(f, how);
    (another, words)
}

/// `f`'s words as `filter_phrase` gives them, and whether they say every
/// one of its predicates (a predicate with no words yet is left out of
/// them).
fn filter_phrase_said(f: &ObjectFilter, how: Phrase) -> (bool, String, bool) {
    use crate::target::{Predicate as P, SourceRelation};
    let plural = how.plural;
    let n = count(plural);
    if f.is_itself() {
        return (false, tr!("filter-this"), true);
    }
    if f.is_enchanted_or_equipped() {
        return (false, tr!("filter-attached"), true);
    }
    // Whether a predicate went unsaid.
    let mut unsaid = false;
    // Modifiers before the noun in English, nearest first once reversed:
    // "nontoken", combat and tapped status, "non-" types, supertypes,
    // colors, subtypes.
    let (mut other, mut not_types, mut supertypes, mut not_subtypes, mut colors) =
        (vec![], vec![], vec![], vec![], vec![]);
    // One list per `Subtype` predicate.
    let mut subtypes: Vec<Vec<String>> = vec![];
    // One group per `Type` predicate: each is "X or Y", and they all hold
    // ("artifact creature").
    let mut types: Vec<Vec<CardType>> = vec![];
    // Modifiers after the noun in English: keywords, status, controller.
    let mut after: Vec<Box<dyn Fn(String) -> String>> = vec![];
    let mut without_kw: Vec<Box<dyn Fn(String) -> String>> = vec![];
    let mut status: Vec<Box<dyn Fn(String) -> String>> = vec![];
    let mut controller: Vec<Box<dyn Fn(String) -> String>> = vec![];
    // Rule 109.4: cards in a graveyard, a library or a hand are said by whose
    // it is; an owner elsewhere, next to the noun ("a card you own in
    // exile").
    let zone_owner = match f.zone {
        FilterZone::Graveyard | FilterZone::Library | FilterZone::Hand => {
            f.all.iter().find_map(|p| match p {
                P::Owner(whose) | P::Controller(whose) if *whose != ControllerFilter::Any => {
                    Some(whose)
                }
                _ => None,
            })
        }
        _ => None,
    };
    let mut owner: Option<&'static str> = None;
    // Rule 111.1: "token" follows the noun ("creature token"); "X or Y"
    // alternatives (`AnyOf`) stand for the noun when no type does.
    let (mut token, mut another) = (false, false);
    // Their words, and whether they're types alone, before the noun ("an
    // artifact or Saga card"), or each has its own ("a legendary card or
    // artifact card").
    let mut alternatives: Option<(Vec<String>, bool)> = None;
    // Of a permanent type (rule 110.4: "a permanent card").
    let mut permanent = false;
    // Combat and tapped status, read before the noun ("unblocked attacking
    // creature", "untapped land").
    let mut states: Vec<&'static str> = vec![];
    // What `.except(..)` leaves out, said after everything else ("that
    // isn't a basic land"); an exception with a quality that has no words
    // yet is only said to be there ("(with exceptions)"), never as words
    // that would leave out more than it does.
    let (mut excepted, mut excepted_unsaid): (Vec<String>, bool) = (vec![], false);
    let predicates: Vec<P> = f
        .all
        .iter()
        .map(|p| match p {
            P::Not(inner) => match &**inner {
                P::AnyOf(alts) => match excepted_quality(f, alts) {
                    Some(q) => P::Not(Box::new(q)),
                    None => {
                        let words: Option<Vec<String>> = alts
                            .iter()
                            .map(|alt| excepted_words(f, alt, plural))
                            .collect();
                        match words {
                            Some(words) => excepted.push(or_list(&words)),
                            None => excepted_unsaid = true,
                        }
                        p.clone()
                    }
                },
                _ => p.clone(),
            },
            P::AnyOf(alternatives) => as_one_list(f, alternatives),
            _ => p.clone(),
        })
        .collect();
    // Rule 702.62b: a card in exile with suspend and a time counter on it is
    // "suspended".
    let said_suspended = [
        P::WithKeywordAbility(KeywordAbility::Suspend),
        P::Counter(CounterKind::time()),
    ];
    let suspended = f.zone == FilterZone::Exile && said_suspended.iter().all(|p| f.has(p));
    if suspended {
        other.push(Modifier::Message("filter-suspended"));
    }
    unsaid |= excepted_unsaid;
    for p in predicates
        .iter()
        .filter(|p| !(suspended && said_suspended.contains(p)))
    {
        match p {
            // Said by the zone's words ("in your graveyard").
            P::Owner(_) | P::Controller(_) if zone_owner.is_some() => {}
            P::Not(inner) => match &**inner {
                P::Source(SourceRelation::Itself) => another = true,
                P::Type(ts) => not_types.push(ts.iter().map(|t| card_type_name(*t, 1)).collect()),
                P::Supertype(ss) => supertypes.push(Modifier::NonSupertype(
                    ss.iter().map(|s| supertype_name(*s)).collect(),
                )),
                P::Keyword(k) => {
                    let k = keyword_name(k);
                    without_kw.push(Box::new(move |noun| {
                        tr!("filter-without", noun = noun, keyword = k.clone())
                    }))
                }
                P::WithKeywordAbility(k) => {
                    let k = keyword_ability_name(*k);
                    without_kw.push(Box::new(move |noun| {
                        tr!("filter-without", noun = noun, keyword = k.clone())
                    }))
                }
                // "Another target creature".
                P::IsTarget(_) => another = true,
                P::Attacking => states.push("filter-nonattacking"),
                P::FaceDown => other.push(Modifier::Message("filter-face-up")),
                P::Tapped if !how.without_untapped => states.push("filter-untapped"),
                P::Token => other.push(Modifier::Message("filter-nontoken")),
                P::Color(cs) => colors.push(Modifier::NonColor(
                    cs.iter().map(|c| c.to_string()).collect(),
                )),
                P::Subtype(ss) => not_subtypes.push(Modifier::NonSubtype(ss.clone())),
                P::Controller(ControllerFilter::You) => {
                    controller.push(Box::new(|noun| tr!("filter-you-dont-control", noun = noun)))
                }
                P::Owner(ControllerFilter::You) => {
                    status.push(Box::new(|noun| tr!("filter-you-dont-own", noun = noun)))
                }
                P::DeclaredThisCombat(_) => status.push(Box::new(|noun| {
                    tr!("filter-not-declared-this-combat", noun = noun)
                })),
                // Rule 122.1: "with no counters on it".
                P::AnyCounter => status.push(Box::new(move |noun| {
                    tr!("filter-with-no-counters", noun = noun, count = n)
                })),
                P::Counter(kind) => {
                    let kind = counter_name(kind);
                    status.push(Box::new(move |noun| {
                        tr!(
                            "filter-with-no-counter-kind",
                            noun = noun,
                            counter = kind.clone(),
                            count = n
                        )
                    }))
                }
                // Rule 201.2: "not named [name]".
                P::Name(name) => {
                    let name = name.clone();
                    status.push(Box::new(move |noun| {
                        tr!(
                            "filter-not-named",
                            noun = noun,
                            name = Arg::Name(name.clone())
                        )
                    }))
                }
                // "Untapped" said by the words around it.
                P::Tapped => {}
                // An exception said apart (`excepted`).
                P::AnyOf(_) => {}
                _ => unsaid = true,
            },
            P::Token => token = true,
            P::AnyOf(filters) => {
                let bare = plain_alternatives(f, filters);
                let mut words = vec![];
                // Whether one of them says nothing of its own ("a card or a
                // card"): then none is said.
                let mut empty = false;
                for alt in filters {
                    let mut alt = alt.clone();
                    if bare {
                        alt.zone = FilterZone::Any;
                    } else if alt.zone == FilterZone::Any {
                        alt.zone = f.zone;
                    }
                    let how = Phrase {
                        plural: plural && !bare,
                        without_zone: how.without_zone || alt.zone == f.zone,
                        alternative: true,
                        ..Phrase::default()
                    };
                    let (_, phrase, said) = filter_phrase_said(&alt, how);
                    if !said {
                        unsaid = true;
                        let nothing = ObjectFilter::in_zone(alt.zone);
                        empty |= phrase == filter_phrase(&nothing, how).1;
                    }
                    words.push(phrase);
                }
                if !empty {
                    alternatives = Some((words, bare));
                }
            }
            P::Supertype(ss) => supertypes.push(Modifier::Supertype(
                ss.iter().map(|s| supertype_name(*s)).collect(),
            )),
            P::Color(cs) => {
                colors.push(Modifier::Color(cs.iter().map(|c| c.to_string()).collect()))
            }
            P::Subtype(ss) => subtypes.push(ss.clone()),
            // Rule 110.4: a permanent, said by the noun on the battlefield.
            P::Type(ts) if CardType::PERMANENT_TYPES.iter().all(|t| ts.contains(t)) => {
                permanent = true;
            }
            P::Type(ts)
                if CardType::PERMANENT_TYPES
                    .iter()
                    .all(|t| ts.contains(t) != (*t == CardType::Land)) =>
            {
                permanent = true;
                let land = vec![card_type_name(CardType::Land, 1)];
                if !not_types.contains(&land) {
                    not_types.push(land);
                }
            }
            P::Type(ts) => types.push(ts.clone()),
            P::Keyword(k) => {
                let k = keyword_name(k);
                after.push(Box::new(move |noun| {
                    tr!("filter-with", noun = noun, keyword = k.clone())
                }))
            }
            P::WithKeywordAbility(k) => {
                let k = keyword_ability_name(*k);
                after.push(Box::new(move |noun| {
                    tr!("filter-with", noun = noun, keyword = k.clone())
                }))
            }
            P::Tapped if !how.without_tapped => states.push("filter-tapped"),
            // "Tapped" said by the words around it.
            P::Tapped => {}
            P::Unblocked => states.push("filter-unblocked"),
            P::Blocked => states.push("filter-blocked"),
            P::Attacking => states.push("filter-attacking"),
            P::AttackingAlone => {
                status.push(Box::new(|noun| tr!("filter-attacking-alone", noun = noun)))
            }
            P::BlockingAlone => {
                status.push(Box::new(|noun| tr!("filter-blocking-alone", noun = noun)))
            }
            // Rule 702.22c.
            P::BandedWith(other) => {
                let other = describe_filter(other);
                status.push(Box::new(move |noun| {
                    tr!("filter-banded-with", noun = noun, other = other.clone())
                }))
            }
            P::InCombat => status.push(Box::new(|noun| tr!("filter-in-combat", noun = noun))),
            P::DeclaredThisCombat(_) => status.push(Box::new(|noun| {
                tr!("filter-declared-this-combat", noun = noun)
            })),
            P::ManaValue { min, max } => status.push(within(MANA_VALUE, number(min), number(max))),
            P::ManaValueAmount { min, max } => {
                status.push(within(MANA_VALUE, computed(min), computed(max)))
            }
            P::Power { min, max } => status.push(within(POWER, number(min), number(max))),
            P::PowerAmount { min, max } => status.push(within(POWER, computed(min), computed(max))),
            P::Toughness { min, max } => status.push(within(TOUGHNESS, number(min), number(max))),
            P::ToughnessAmount { min, max } => {
                status.push(within(TOUGHNESS, computed(min), computed(max)))
            }
            // Rule 208.1.
            P::GreatestPowerAmongItsControllers => status.push(Box::new(move |noun| {
                tr!("filter-greatest-power", noun = noun, count = n)
            })),
            // Rule 202.3.
            P::GreatestManaValueAmong(among) => {
                let among = describe_filter_plural(among);
                status.push(Box::new(move |noun| {
                    tr!(
                        "filter-greatest-mana-value",
                        noun = noun,
                        among = among.clone(),
                        count = n
                    )
                }))
            }
            P::ManaValueParity(odd) => {
                let word = if *odd == 1 {
                    "filter-mana-value-odd"
                } else {
                    "filter-mana-value-even"
                };
                status.push(Box::new(move |noun| {
                    crate::i18n::message(word, &[("noun", noun.into())])
                }))
            }
            // "Aura that's attached to a permanent" (rule 303.4).
            P::AttachedToPermanent => status.push(Box::new(|noun| {
                tr!("filter-attached-to-permanent", noun = noun)
            })),
            // Rule 406.6: "exiled with [this]", the source's linked exile.
            P::Source(SourceRelation::ExiledWithIt) => {
                status.push(Box::new(|noun| tr!("filter-exiled-with-it", noun = noun)))
            }
            P::Controller(ControllerFilter::You) => {
                controller.push(Box::new(|noun| tr!("filter-you-control", noun = noun)))
            }
            P::Controller(ControllerFilter::Opponent) => controller.push(Box::new(move |noun| {
                tr!("filter-opponent-controls", noun = noun, count = n)
            })),
            // Rule 109.4: said, as whoever it is: "target creature that
            // player controls".
            P::Controller(
                ControllerFilter::ThatPlayer
                | ControllerFilter::TriggeringPlayer
                | ControllerFilter::TargetPlayer(_)
                | ControllerFilter::Specific(_),
            ) => controller.push(Box::new(|noun| {
                tr!("filter-that-player-controls", noun = noun)
            })),
            P::Controller(ControllerFilter::DefendingPlayer) => controller.push(Box::new(|noun| {
                tr!("filter-defending-player-controls", noun = noun)
            })),
            P::Controller(ControllerFilter::Any) | P::Owner(ControllerFilter::Any) => {}
            P::Owner(ControllerFilter::You) => {
                owner = Some("filter-you-own");
            }
            P::Owner(ControllerFilter::Opponent) => {
                owner = Some("filter-opponent-owns");
            }
            // Rule 105.2.
            P::Multicolored => other.push(Modifier::Message("filter-multicolored")),
            P::ColorCount { max: Some(0), .. } => {
                other.push(Modifier::Message("filter-colorless"));
            }
            P::ColorCount {
                min: Some(1),
                max: Some(1),
            } => other.push(Modifier::Message("filter-monocolored")),
            P::ColorCount {
                min: Some(min),
                max: Some(max),
            } if min == max => {
                let colors = *min;
                status.push(Box::new(move |noun| {
                    tr!(
                        "filter-exactly-colors",
                        noun = noun,
                        colors = colors,
                        count = n
                    )
                }))
            }
            P::FaceDown => other.push(Modifier::Message("filter-face-down")),
            // Rule 903.3.
            P::Commander => status.push(Box::new(move |noun| {
                tr!("filter-commander", noun = noun, count = n)
            })),
            // Rule 609.7a: said by the noun ("a red source").
            P::ChoosableDamageSource if f.zone == FilterZone::Any => {}
            // Rule 201.2.
            P::SameNameAsTarget(_) | P::SameNameAs(_) | P::Source(SourceRelation::ChosenName) => {
                status.push(Box::new(|noun| tr!("filter-with-that-name", noun = noun)))
            }
            P::Source(SourceRelation::ChosenColor) => status.push(Box::new(|noun| {
                tr!("filter-of-the-chosen-color", noun = noun)
            })),
            P::Source(SourceRelation::ChosenType) => status.push(Box::new(|noun| {
                tr!("filter-of-the-chosen-type", noun = noun)
            })),
            // Rule 122.1: "with a counter on it".
            P::AnyCounter => status.push(Box::new(move |noun| {
                tr!("filter-with-counters", noun = noun, count = n)
            })),
            // Rule 122.1: "with N or more [kind] counters on it".
            P::CountersAtLeast { kind, min } => {
                let kind = counter_name(kind);
                let min = *min;
                status.push(Box::new(move |noun| {
                    tr!(
                        "filter-with-counters-at-least",
                        noun = noun,
                        counter = kind.clone(),
                        min = min,
                        count = n
                    )
                }))
            }
            P::Counter(kind) => {
                let kind = counter_name(kind);
                status.push(Box::new(move |noun| {
                    tr!(
                        "filter-with-counter-kind",
                        noun = noun,
                        counter = kind.clone(),
                        count = n
                    )
                }))
            }
            // Rule 201.2: "named [name]".
            P::Name(name) => {
                let name = name.clone();
                status.push(Box::new(move |noun| {
                    tr!("filter-named", noun = noun, name = Arg::Name(name.clone()))
                }))
            }
            // Said as the whole phrase (above), or trivially true.
            P::Source(
                SourceRelation::Itself
                | SourceRelation::EnchantedOrEquipped
                | SourceRelation::EnchantedOrEquippedThen(_),
            ) => {}
            _ => unsaid = true,
        }
    }
    // English order, whatever the filter's: "untapped unblocked attacking".
    states.sort_by_key(|s| {
        [
            "filter-untapped",
            "filter-tapped",
            "filter-unblocked",
            "filter-blocked",
            "filter-attacking",
            "filter-nonattacking",
        ]
        .iter()
        .position(|w| w == s)
    });
    let no_types = types.is_empty() && alternatives.is_none();
    // The noun, and the zone said after it.
    // An alternative's subtype stands for its noun ("Vehicles"); without
    // one it keeps the generic noun ("spell or permanent"). So does a
    // permanent's (rule 109.2: "a Goblin", not "a Goblin permanent").
    let named_by_subtype = how.alternative || f.zone == FilterZone::Battlefield;
    let generic = no_types && !token && !(named_by_subtype && !subtypes.is_empty());
    // Whose graveyard, library or hand.
    let whose = |yours, opponents, that_players, any| match zone_owner {
        Some(ControllerFilter::You) => yours,
        Some(ControllerFilter::Opponent) => opponents,
        Some(_) => that_players,
        None => any,
    };
    let (noun, zone): (Option<&str>, Option<&str>) = match f.zone {
        FilterZone::Battlefield if generic => (Some("noun-permanent"), None),
        FilterZone::Battlefield => (None, None),
        FilterZone::Stack => (Some("noun-spell"), None),
        FilterZone::Graveyard => (
            Some("noun-card"),
            Some(whose(
                "filter-in-your-graveyard",
                "filter-in-an-opponents-graveyard",
                "filter-in-that-players-graveyard",
                "filter-in-a-graveyard",
            )),
        ),
        FilterZone::Library => (
            Some("noun-card"),
            Some(whose(
                "filter-in-your-library",
                "filter-in-an-opponents-library",
                "filter-in-that-players-library",
                "filter-in-a-library",
            )),
        ),
        FilterZone::Hand => (
            Some("noun-card"),
            Some(whose(
                "filter-in-your-hand",
                "filter-in-an-opponents-hand",
                "filter-in-that-players-hand",
                "filter-in-a-hand",
            )),
        ),
        FilterZone::Exile => (Some("noun-card"), Some("filter-in-exile")),
        FilterZone::Command => (Some("noun-card"), Some("filter-in-the-command-zone")),
        FilterZone::Outside => (Some("noun-card"), Some("filter-outside-the-game")),
        FilterZone::Any if f.has(&P::ChoosableDamageSource) => (Some("noun-source"), None),
        FilterZone::Any if generic && permanent => (Some("noun-permanent"), None),
        FilterZone::Any if generic => (Some("noun-object"), None),
        FilterZone::Any => (None, None),
    };
    // "Exiled with this permanent" says the zone already.
    let zone =
        zone.filter(|_| !how.without_zone && !f.has(&P::Source(SourceRelation::ExiledWithIt)));
    // Alternatives with nouns of their own need no other.
    let noun = noun.filter(|_| {
        !(types.is_empty() && !token && matches!(&alternatives, Some((_, bare)) if !bare))
    });
    // The noun, else "token", else the types; the word that takes the
    // plural (the types when nothing follows them: each of "artifacts or
    // creatures", the last group of "artifact creatures"). Several objects
    // of either kind are "X and/or Y".
    let head_noun: Option<String> = if token {
        Some(tr!(
            "noun-token",
            count = if noun.is_none() { n } else { 1 }
        ))
    } else {
        None
    };
    let types_head = noun.is_none() && !token;
    // The type a card's type line ends with comes last ("artifact
    // creature", "enchantment land").
    types.sort_by_key(|group| {
        group.iter().any(|t| {
            matches!(
                t,
                CardType::Creature | CardType::Land | CardType::Planeswalker | CardType::Battle
            )
        })
    });
    let last = types.len().saturating_sub(1);
    // "Artifact, creature or land"; several are "artifacts, creatures
    // and/or lands".
    let either = |mut words: Vec<String>| match words.pop() {
        Some(last) if plural && !words.is_empty() => {
            tr!("list-and-or", first = comma_list(words), last = last)
        }
        Some(last) => {
            words.push(last);
            or_list(&words)
        }
        None => String::new(),
    };
    let type_words: Option<String> = types
        .iter()
        .enumerate()
        .map(|(i, group)| {
            let c = if types_head && i == last { n } else { 1 };
            let words: Vec<String> = group.iter().map(|t| card_type_name(*t, c)).collect();
            if i == last {
                either(words)
            } else {
                or_list(&words)
            }
        })
        .reduce(|a, b| tr!("filter-types", first = a, second = b));
    // With types too, the alternatives are said after everything else
    // ("creature card that's a card with power 6 or greater").
    let (alternatives_words, narrowed) = match alternatives {
        Some((words, _)) if type_words.is_some() => (None, Some(words)),
        Some((words, _)) => (Some(either(words)), None),
        None => (None, None),
    };
    // The subtype standing for the noun of an alternative ("Vehicles").
    let subtype_head = if named_by_subtype && type_words.is_none() && !token && noun.is_none() {
        subtypes.pop().map(|s| {
            let words: Vec<String> = s
                .iter()
                .map(|s| {
                    tr!(
                        "noun-subtype",
                        subtype = Arg::Text(i18n::subtype(s)),
                        count = n
                    )
                })
                .collect();
            or_list(&words)
        })
    } else {
        None
    };
    // "A permanent card", "a permanent spell".
    let says_permanent = matches!(noun, Some("noun-card" | "noun-spell"));
    let zone_noun = noun.map(|key| i18n::message(key, &[("count", Arg::from(n))]));
    let mut phrase = match (type_words.or(alternatives_words), head_noun.or(zone_noun)) {
        (Some(t), Some(noun)) => tr!("filter-typed-noun", types = t, noun = noun),
        (Some(t), None) => t,
        (None, Some(noun)) => noun,
        (None, None) => subtype_head.unwrap_or_default(),
    };
    let pre: Vec<Modifier> = other
        .into_iter()
        .chain(states.into_iter().map(Modifier::Message))
        .chain(not_types.into_iter().map(Modifier::NonType))
        .chain(supertypes)
        .chain(not_subtypes)
        .chain(colors)
        .chain(subtypes.into_iter().map(Modifier::Subtype))
        .chain((permanent && says_permanent).then_some(Modifier::Message("filter-permanent")))
        .collect();
    for m in pre.iter().rev() {
        phrase = m.apply(phrase);
    }
    // Said, like the zone, by the words around it ("you own from outside the
    // game").
    let said_around = how.without_zone && f.zone != FilterZone::Battlefield;
    if let Some(owner) = owner.filter(|_| !said_around) {
        phrase = i18n::message(
            owner,
            &[("noun", Arg::Text(phrase)), ("count", Arg::from(n))],
        );
    }
    if let Some(zone) = zone {
        phrase = i18n::message(
            zone,
            &[("noun", Arg::Text(phrase)), ("count", Arg::from(n))],
        );
    }
    // "A creature you control with flying".
    for m in controller
        .iter()
        .chain(&after)
        .chain(&without_kw)
        .chain(&status)
    {
        phrase = m(phrase);
    }
    if let Some(words) = narrowed {
        let words: Vec<String> = match plural {
            true => words,
            false => words.iter().map(|w| with_article(w)).collect(),
        };
        phrase = tr!(
            "filter-that-is",
            noun = phrase,
            what = or_list(&words),
            count = n
        );
    }
    for what in excepted {
        phrase = tr!("filter-except", noun = phrase, what = what, count = n);
    }
    if excepted_unsaid {
        phrase = tr!("filter-except-unsaid", noun = phrase);
    }
    (another, phrase, !unsaid)
}

/// A number the text says something is within ("with power 2 or less"):
/// the messages for exactly it, a range, at most and at least.
type Within = [&'static str; 4];
const MANA_VALUE: Within = [
    "filter-mana-value",
    "filter-mana-value-range",
    "filter-mana-value-at-most",
    "filter-mana-value-at-least",
];
const POWER: Within = [
    "filter-power",
    "filter-power-range",
    "filter-power-at-most",
    "filter-power-at-least",
];
const TOUGHNESS: Within = [
    "filter-toughness",
    "filter-toughness-range",
    "filter-toughness-at-most",
    "filter-toughness-at-least",
];

/// A printed bound in words.
fn number(bound: &Option<impl ToString>) -> Option<String> {
    bound.as_ref().map(ToString::to_string)
}

/// A bound computed as it's used, in words ("X").
fn computed(bound: &Option<Box<Amount>>) -> Option<String> {
    bound.as_deref().map(describe_amount)
}

/// The modifier saying a number is from `min` to `max`.
fn within(
    [exactly, range, at_most, at_least]: Within,
    min: Option<String>,
    max: Option<String>,
) -> Box<dyn Fn(String) -> String> {
    let one = |key, noun, value: &String| {
        i18n::message(
            key,
            &[("noun", Arg::Text(noun)), ("value", value.clone().into())],
        )
    };
    Box::new(move |noun| match (&min, &max) {
        (Some(min), Some(max)) if min == max => one(exactly, noun, min),
        (Some(min), Some(max)) => i18n::message(
            range,
            &[
                ("noun", Arg::Text(noun)),
                ("min", min.clone().into()),
                ("max", max.clone().into()),
            ],
        ),
        (None, Some(max)) => one(at_most, noun, max),
        (Some(min), None) => one(at_least, noun, min),
        (None, None) => noun,
    })
}

/// `f`'s alternatives, without what `f` says of all of them; as one list of
/// types or subtypes when that's all they are ("a Cleric, Rogue or Wizard
/// creature").
fn as_one_list(f: &ObjectFilter, alternatives: &[ObjectFilter]) -> Predicate {
    use crate::target::Predicate as P;
    let alternatives: Vec<ObjectFilter> = alternatives
        .iter()
        .map(|alt| ObjectFilter {
            zone: alt.zone,
            all: alt
                .all
                .iter()
                .filter(|p| !f.all.contains(p))
                .cloned()
                .collect(),
        })
        .collect();
    let same_zone = |alt: &ObjectFilter| alt.zone == FilterZone::Any || alt.zone == f.zone;
    if alternatives.iter().all(same_zone) {
        let types: Option<Vec<Vec<CardType>>> = alternatives
            .iter()
            .map(|alt| match alt.all.as_slice() {
                [P::Type(types)] => Some(types.clone()),
                _ => None,
            })
            .collect();
        let subtypes: Option<Vec<Vec<String>>> = alternatives
            .iter()
            .map(|alt| match alt.all.as_slice() {
                [P::Subtype(subtypes)] => Some(subtypes.clone()),
                _ => None,
            })
            .collect();
        match (types, subtypes) {
            (Some(types), _) => return P::Type(types.concat()),
            (_, Some(subtypes)) => return P::Subtype(subtypes.concat()),
            _ => {}
        }
    }
    P::AnyOf(alternatives)
}

/// Whether the alternatives are only types, said before `f`'s own noun
/// ("artifact or Saga card").
fn plain_alternatives(f: &ObjectFilter, alternatives: &[ObjectFilter]) -> bool {
    !matches!(f.zone, FilterZone::Battlefield | FilterZone::Any)
        && alternatives.iter().all(|alt| {
            (alt.zone == FilterZone::Any || alt.zone == f.zone)
                && alt
                    .all
                    .iter()
                    .all(|p| matches!(p, Predicate::Type(_) | Predicate::Subtype(_)))
        })
}

/// What `f` excepts with `.except(alt)`, in words ("a basic land",
/// "attacking creatures"), without the zone when it's `f`'s: `None` when
/// the words would leave out a quality of `alt` that `f` doesn't already
/// have (one with no words yet), since they'd read as excepting more than
/// `alt` does.
fn excepted_words(f: &ObjectFilter, alt: &ObjectFilter, plural: bool) -> Option<String> {
    if alt.all.iter().all(|p| f.all.contains(p)) {
        return None;
    }
    let (another, words, said) = filter_phrase_said(
        alt,
        Phrase {
            plural,
            without_zone: alt.zone == f.zone,
            ..Phrase::default()
        },
    );
    if !said {
        return None;
    }
    Some(if plural || another {
        with_another(another, plural, words)
    } else if determined(alt) {
        words
    } else {
        with_article(&words)
    })
}

/// The one quality `.except(alts)` takes away from `f`, when it's one the
/// words say as "non-X" or the like ("non-Elemental creature" for a
/// creature except creatures that are Elementals): the excepted filter's
/// predicates that `f` doesn't already have, if that's a single one with
/// words of its own when negated.
fn excepted_quality(f: &ObjectFilter, alts: &[ObjectFilter]) -> Option<Predicate> {
    use crate::target::{Predicate as P, SourceRelation};
    let [what] = alts else { return None };
    if what.zone != FilterZone::Any && what.zone != f.zone {
        return None;
    }
    let mut rest = what.all.iter().filter(|p| !f.all.contains(p));
    let (Some(p), None) = (rest.next(), rest.next()) else {
        return None;
    };
    matches!(
        p,
        P::Type(_)
            | P::Subtype(_)
            | P::Color(_)
            | P::Token
            | P::Keyword(_)
            | P::WithKeywordAbility(_)
            | P::Source(SourceRelation::Itself)
            | P::Controller(ControllerFilter::You)
            | P::Owner(ControllerFilter::You)
            | P::AnyCounter
            | P::Counter(_)
            | P::Name(_)
    )
    .then(|| p.clone())
}

pub fn describe_target_filter(filter: &TargetFilter) -> String {
    if i18n::wordless() {
        return String::new();
    }
    target_filter_phrase(filter, false).1
}

/// `filter` singular or `plural`, without "another" (see `filter_phrase`).
fn target_filter_phrase(filter: &TargetFilter, plural: bool) -> (bool, String) {
    let n = count(plural);
    match filter {
        TargetFilter::Object(f) => filter_phrase(
            f,
            Phrase {
                plural,
                ..Phrase::default()
            },
        ),
        TargetFilter::Player(ControllerFilter::Opponent) => {
            (false, tr!("target-opponent", count = n))
        }
        // "Target player who [condition]": the legal choices say who.
        TargetFilter::Player(_) | TargetFilter::PlayerWhere { .. } => {
            (false, tr!("target-player", count = n))
        }
        TargetFilter::AnyTarget => (false, tr!("target-any", count = n)),
        TargetFilter::PlayerOrPlaneswalker => {
            (false, tr!("target-player-or-planeswalker", count = n))
        }
        TargetFilter::StackAbility {
            controller,
            triggered_only,
            activated_only,
            loyalty_only,
            source,
            single_target,
            with_targets,
            targeting,
        } => {
            let mut s = if *triggered_only {
                tr!("target-triggered-ability", count = n)
            } else if *loyalty_only {
                tr!("target-loyalty-ability", count = n)
            } else if *activated_only {
                tr!("target-activated-ability", count = n)
            } else {
                tr!("target-activated-or-triggered-ability", count = n)
            };
            if let Some(f) = source {
                let source = describe_filter(f);
                // Rule 606.1: "loyalty ability of a planeswalker".
                s = if *loyalty_only {
                    tr!("target-of-source", noun = s, source = source)
                } else {
                    tr!("target-from-source", noun = s, source = source)
                };
            }
            if *single_target {
                s = tr!("target-single-target", noun = s);
            }
            if *with_targets {
                s = tr!("target-with-targets", noun = s);
            }
            // Rule 115.9b: "... that targets you or a creature you control".
            if let Some(t) = targeting {
                let who = |c: &ControllerFilter| match c {
                    ControllerFilter::You => "you",
                    ControllerFilter::Opponent => "opponent",
                    _ => "other",
                };
                s = match (&t.objects, &t.players) {
                    (Some(f), Some(c)) => tr!(
                        "target-that-targets-player-or",
                        noun = s,
                        player = who(c),
                        objects = describe_filter_a(f)
                    ),
                    (Some(f), None) => {
                        tr!(
                            "target-that-targets",
                            noun = s,
                            objects = describe_filter_a(f)
                        )
                    }
                    (None, Some(c)) => {
                        tr!("target-that-targets-player", noun = s, player = who(c))
                    }
                    (None, None) => s,
                };
            }
            if *controller == ControllerFilter::You {
                s = tr!("filter-you-control", noun = s);
            }
            (false, s)
        }
        // "The new target must be [something]": what it must be.
        TargetFilter::AllOf(filters) => filters
            .last()
            .map(|f| target_filter_phrase(f, plural))
            .unwrap_or_default(),
        TargetFilter::AnyOf(filters) => {
            let phrases: Vec<(bool, String)> = filters
                .iter()
                .map(|f| target_filter_phrase(f, plural))
                .collect();
            let another = !phrases.is_empty() && phrases.iter().all(|(a, _)| *a);
            let words = phrases
                .into_iter()
                .map(|(a, w)| with_another(a && !another, plural, w))
                .reduce(|a, b| tr!("list-or", first = a, last = b))
                .unwrap_or_default();
            (another, words)
        }
    }
}

/// A number of targets in words: the number, "X", or "the stated number
/// of" for one computed otherwise.
fn target_count(a: &Amount) -> String {
    match a {
        Amount::Fixed(n) => n.to_string(),
        Amount::X => "X".into(),
        _ => tr!("target-stated-number"),
    }
}

/// A target spec as rules text puts it: "target creature", "another target
/// creature", "up to one target player", "up to X other target creatures",
/// "3 damage divided among any number of targets" (`divided`: what is, when
/// the spec divides something).
pub fn describe_spec(spec: &TargetSpec, divided: Option<&Divided>) -> String {
    spec_phrase(spec, divided, None)
}

/// What an effect divides or distributes among its targets (rule 601.2d).
/// The spec has only how much; this is what the effect does with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Divided {
    Damage,
    /// "Prevent the next 5 damage ..., divided as you choose".
    Prevention,
    Counters(CounterKind),
}

impl Divided {
    /// What `effect` gives each target its share of (`Amount::Listings`): the
    /// first instruction that does, as a later one can only undo it.
    pub fn by(effect: &Effect) -> Option<Divided> {
        struct Shares(Option<Divided>);
        impl crate::walk::Visitor for Shares {
            fn effect(&mut self, e: &mut Effect) -> bool {
                if self.0.is_none() {
                    self.0 = match e {
                        Effect::DealDamage { amount, .. } => {
                            is_share(amount).then_some(Divided::Damage)
                        }
                        Effect::PutCounters { counter, count, .. } => {
                            is_share(count).then(|| Divided::Counters(counter.clone()))
                        }
                        Effect::DamageShield(shield) => {
                            is_share(shield).then_some(Divided::Prevention)
                        }
                        _ => None,
                    };
                }
                self.0.is_none()
            }
        }
        fn is_share(part: &(impl crate::walk::Walk + Clone)) -> bool {
            let mut found = false;
            crate::walk::each_amount(&mut part.clone(), &mut |a| {
                found |= *a == Amount::Listings;
            });
            found
        }
        let mut shares = Shares(None);
        crate::walk::Walk::walk(&mut effect.clone(), &mut shares);
        shares.0
    }

    /// So much of it: "3 damage", "X +1/+1 counters".
    fn of(&self, total: &Amount) -> String {
        match self {
            Divided::Damage => tr!("target-divided-damage", amount = describe_amount(total)),
            Divided::Prevention => {
                tr!("target-divided-prevention", amount = describe_amount(total))
            }
            Divided::Counters(kind) => i18n::message(
                "counters",
                &[
                    ("count", amount_arg(total)),
                    ("counter", Arg::Text(counter_name(kind))),
                ],
            ),
        }
    }
}

/// A target spec as a prompt to choose it puts it (rule 601.2c): as
/// [`describe_spec`], with the number of targets as it's known now
/// (`count`; "X" while it's the X still to be announced) and "any target"
/// as "a target". `divided`: what it divides, and how much when that's known.
pub fn describe_spec_prompt(
    spec: &TargetSpec,
    count: Option<u32>,
    divided: (Option<&Divided>, Option<u32>),
) -> String {
    let (what, total) = divided;
    let target = spec_phrase(spec, what, Some((count, total)));
    match (spec.divided_total(), what) {
        (Some(_), Some(Divided::Counters(_))) => tr!("targets-prompt-distribute", target = target),
        (Some(_), Some(_)) => tr!("targets-prompt-divide", target = target),
        _ => tr!("targets-prompt", target = target),
    }
}

/// What `spec` targets, however many and whatever the others are ("creature
/// you control" for "up to two other target creatures you control").
pub(super) fn what_it_targets(spec: &TargetSpec) -> String {
    target_filter_phrase(&spec.filter, false).1
}

/// [`describe_spec`], or with `prompt` what [`describe_spec_prompt`] asks
/// for, with that count and that total to divide.
fn spec_phrase(
    spec: &TargetSpec,
    what_divided: Option<&Divided>,
    prompt: Option<(Option<u32>, Option<u32>)>,
) -> String {
    if i18n::wordless() {
        return String::new();
    }
    let divided = spec.divided_total();
    let plural = divided.is_some() || spec.max_count.is_some() || spec.any_number;
    let (another, what) = match (&spec.filter, prompt) {
        (TargetFilter::AnyTarget, Some(_)) if !plural => (false, tr!("targets-a-target")),
        (filter, _) => target_filter_phrase(filter, plural),
    };
    let target_count = |a: &Amount| match (a, prompt) {
        (Amount::Fixed(_) | Amount::X, _) | (_, None) => target_count(a),
        (_, Some((Some(n), _))) => n.to_string(),
        (_, Some((None, _))) => "X".to_string(),
    };
    let target = match &spec.filter {
        TargetFilter::AnyTarget => what,
        _ => tr!("target-word", what = what),
    };
    let target = match (another, plural) {
        (false, _) => target,
        (true, false) => tr!("target-another", target = target),
        (true, true) => tr!("target-other", target = target),
    };
    let mut s = if let Some(total) = divided {
        // The total, or in a prompt what it's known to be now.
        let total = match prompt {
            Some((_, Some(known))) => Amount::Fixed(known as i32),
            _ => total,
        };
        let mut amount = match what_divided {
            Some(what) => what.of(&total),
            None => describe_amount(&total),
        };
        if spec.divide_up_to {
            amount = tr!("target-divided-at-most", amount = amount);
        }
        // "Divide 3 damage among ...", but "3 damage divided among ...".
        let how = match (what_divided, prompt) {
            (Some(_), Some(_)) => "asked",
            (Some(Divided::Counters(_)), None) => "distributed",
            _ => "divided",
        };
        match &spec.max_count {
            Some(n) => tr!(
                "target-divided-up-to",
                how = how,
                amount = amount,
                count = target_count(n),
                target = target
            ),
            None => tr!(
                "target-divided-any",
                how = how,
                amount = amount,
                target = target
            ),
        }
    } else if let Some(n) = &spec.max_count {
        let n = target_count(n);
        if spec.exact_count {
            tr!("target-exactly", count = n, target = target)
        } else {
            tr!("target-up-to", count = n, target = target)
        }
    } else if spec.any_number {
        tr!("target-any-number", target = target)
    } else if spec.optional {
        tr!("target-up-to-one", target = target)
    } else {
        target
    };
    for t in &spec.together {
        s = tr!(
            "target-with-condition",
            spec = s,
            condition = describe_together(t)
        );
    }
    s
}

pub fn describe_together(t: &Together) -> String {
    if i18n::wordless() {
        return String::new();
    }
    match t {
        Together::TotalManaValueAtMost(Amount::Fixed(n)) => {
            tr!("together-total-mana-value-at-most", value = *n)
        }
        Together::TotalManaValueAtMost(_) => tr!("together-limited-total-mana-value"),
        Together::TotalManaValueAtLeast(Amount::Fixed(n)) => {
            tr!("together-total-mana-value-at-least", value = *n)
        }
        Together::TotalManaValueAtLeast(Amount::X) => tr!("together-total-mana-value-x"),
        Together::TotalManaValueAtLeast(_) => tr!("together-a-total-mana-value"),
        Together::TotalPowerAtMost(Amount::Fixed(n)) => {
            tr!("together-total-power-at-most", value = *n)
        }
        Together::TotalPowerAtLeast(Amount::Fixed(n)) => {
            tr!("together-total-power-at-least", value = *n)
        }
        Together::TotalPowerAtMost(_) | Together::TotalPowerAtLeast(_) => {
            tr!("together-limited-total-power")
        }
        Together::Share(SharedQuality::CardType) => tr!("together-share-card-type"),
        Together::Share(SharedQuality::PermanentType) => tr!("together-share-permanent-type"),
        Together::Share(SharedQuality::CreatureType) => tr!("together-share-creature-type"),
        Together::Share(SharedQuality::Color) => tr!("together-share-color"),
        Together::Share(SharedQuality::Name) => tr!("together-same-name"),
        Together::Share(SharedQuality::LandType) => tr!("together-share-land-type"),
        Together::ShareNo(SharedQuality::CardType) => tr!("together-share-no-card-type"),
        Together::ShareNo(SharedQuality::PermanentType) => tr!("together-share-no-permanent-type"),
        Together::ShareNo(SharedQuality::CreatureType) => tr!("together-share-no-creature-type"),
        Together::ShareNo(SharedQuality::Color) => tr!("together-share-no-color"),
        Together::ShareNo(SharedQuality::Name) => tr!("together-share-no-name"),
        Together::ShareNo(SharedQuality::LandType) => tr!("together-share-no-land-type"),
        Together::DifferentNames => tr!("together-different-names"),
        Together::ManaSymbolsAtLeast { color, n } => tr!(
            "together-mana-symbols",
            count = *n,
            color = color.to_string()
        ),
        Together::CardTypesAtLeast(n) => tr!("together-card-types", count = *n),
        Together::EachMatchesADifferent(filters) if filters.len() == 1 => {
            tr!("together-that-is", what = describe_filter_a(&filters[0]))
        }
        Together::EachMatchesADifferent(filters) => {
            let each: Vec<String> = filters.iter().map(describe_filter_a).collect();
            tr!("together-one-per-description", what = and_list(&each))
        }
        Together::AtMost(Amount::Fixed(n)) => tr!("together-at-most", count = *n),
        Together::AtMost(_) => tr!("together-at-most-stated"),
        Together::AtLeast(Amount::Fixed(n)) => tr!("together-at-least", count = *n),
        Together::AtLeast(_) => tr!("together-at-least-stated"),
        Together::DifferentPowers => tr!("together-different-powers"),
        Together::EqualToughness => tr!("together-equal-toughness"),
        Together::DifferentManaValues => tr!("together-different-mana-values"),
        Together::SameOwner => tr!("together-same-owner"),
        Together::EachSharesANameWithADifferent(_) => tr!("together-same-name-as-different"),
        Together::OnePerCardTypeAmongEvents { .. } => tr!("together-one-per-card-type"),
    }
}

/// Costs in words, joined by commas ("{T}, Sacrifice this").
pub fn costs_list(costs: &[Cost]) -> String {
    if i18n::wordless() {
        return String::new();
    }
    comma_list(describe_costs(costs))
}

/// Each of `costs` in words, those that ask for the same thing told as one
/// ("Exile 4 other cards in your graveyard").
pub(crate) fn describe_costs(costs: &[Cost]) -> Vec<String> {
    let mut told: Vec<(&Cost, usize)> = vec![];
    for cost in costs {
        match told.iter_mut().find(|(c, _)| *c == cost) {
            Some((_, n)) if describe_several(cost, 2).is_some() => *n += 1,
            _ => told.push((cost, 1)),
        }
    }
    told.into_iter()
        .map(|(cost, n)| match n {
            1 => describe_cost(cost),
            n => describe_several(cost, n).unwrap_or_default(),
        })
        .collect()
}

/// `cost`, which names one object, paid `n` times over, `n` at least 2;
/// `None` for one that names none.
fn describe_several(cost: &Cost, n: usize) -> Option<String> {
    Some(match cost {
        Cost::SacrificeMatching(f) => tr!(
            "cost-sacrifice-count",
            count = n,
            what = describe_filter_plural(f)
        ),
        Cost::ExileMatching(f) => tr!(
            "cost-exile-count",
            count = n,
            what = describe_filter_plural(f)
        ),
        Cost::DiscardMatching(f) => tr!(
            "cost-discard-count",
            count = n,
            what = describe_discarded(f, true)
        ),
        Cost::DiscardCard => tr!(
            "cost-discard-count",
            count = n,
            what = describe_discarded(&ObjectFilter::card_in_hand(), true)
        ),
        _ => return None,
    })
}

pub fn describe_ability(a: &Ability) -> String {
    if i18n::wordless() {
        return String::new();
    }
    match a {
        Ability::Keyword(k) => capitalized(&keyword_name(k)),
        Ability::Kicker(c) => tr!("ability-kicker", cost = c.to_string()),
        Ability::Multikicker(c) => tr!("ability-multikicker", cost = c.to_string()),
        Ability::Replicate(crate::ability::ReplicateCost::Mana(c)) => {
            tr!("ability-replicate", cost = c.to_string())
        }
        Ability::Replicate(crate::ability::ReplicateCost::ItsManaCost) => {
            tr!("ability-replicate-its-mana-cost")
        }
        Ability::Replicate(crate::ability::ReplicateCost::Costs(costs)) => {
            tr!("ability-replicate-costs", costs = costs_list(costs))
        }
        Ability::Buyback(costs) => tr!("ability-buyback", costs = costs_list(costs)),
        Ability::Splice { onto, costs } => tr!(
            "ability-splice",
            onto = describe_filter(onto),
            costs = costs_list(costs)
        ),
        Ability::Spliced { name, .. } => tr!("ability-spliced", card = i18n::Arg::name(name)),
        Ability::Entwine(costs) => tr!("ability-entwine", costs = costs_list(costs)),
        Ability::Offering(quality) => {
            tr!("ability-offering", quality = describe_filter(quality))
        }
        Ability::Offspring(c) => tr!("ability-offspring", cost = c.to_string()),
        Ability::KickerCost(costs) => tr!("ability-kicker-costs", costs = costs_list(costs)),
        Ability::Flashback(c) => tr!("ability-flashback", cost = c.to_string()),
        Ability::Miracle(c) => tr!("ability-miracle", cost = c.to_string()),
        Ability::Madness(c) => tr!("ability-madness", cost = c.to_string()),
        Ability::MadnessAdditionalCost(c) => tr!("ability-madness", cost = describe_cost(c)),
        Ability::Warp { cost, additional } if additional.is_empty() => {
            tr!("ability-warp", cost = cost.to_string())
        }
        Ability::Warp { cost, additional } => tr!(
            "ability-warp-with",
            cost = cost.to_string(),
            costs = costs_list(additional)
        ),
        Ability::Blitz { cost, additional } if additional.is_empty() => {
            tr!("ability-blitz", cost = cost.to_string())
        }
        Ability::Blitz { cost, additional } => tr!(
            "ability-blitz-with",
            cost = cost.to_string(),
            costs = costs_list(additional)
        ),
        Ability::Freerunning { cost, additional } => {
            crate::mechanics::freerunning::describe(cost, additional)
        }
        Ability::Dash(c) => tr!("ability-dash", cost = c.to_string()),
        Ability::Mayhem(Some(c)) => tr!("ability-mayhem", cost = c.to_string()),
        Ability::Mayhem(None) => tr!("ability-mayhem-plain"),
        Ability::Harmonize(c) => tr!("ability-harmonize", cost = c.to_string()),
        Ability::Escalate(costs) => tr!("ability-escalate", costs = costs_list(costs)),
        Ability::Emerge { cost, .. } => tr!("ability-emerge", cost = cost.to_string()),
        Ability::BeamMeUp { cost, .. } => tr!("ability-beam-me-up", cost = cost.to_string()),
        Ability::Companion(_) => tr!("ability-companion"),
        Ability::Escape { cost, additional } => tr!(
            "ability-escape",
            cost = cost.to_string(),
            costs = costs_list(additional)
        ),
        Ability::MoreThanMeetsTheEye(c) => {
            tr!("ability-more-than-meets-the-eye", cost = c.to_string())
        }
        Ability::Disturb(c) => tr!("ability-disturb", cost = c.to_string()),
        Ability::Cleave { cost, .. } => tr!("ability-cleave", cost = cost.to_string()),
        Ability::Overload { cost, .. } => tr!("ability-overload", cost = cost.to_string()),
        Ability::Foretell(c) => tr!("ability-foretell", cost = c.to_string()),
        Ability::Suspend(Some(c)) => tr!(
            "ability-suspend",
            count = c.count.map_or("X".to_string(), |n| n.to_string()),
            cost = c.cost.to_string()
        ),
        Ability::Suspend(None) => tr!("ability-suspend-gained"),
        Ability::Equip(c) => tr!("ability-equip", cost = c.to_string()),
        Ability::EquipPlaneswalker(c) => tr!("ability-equip-planeswalker", cost = c.to_string()),
        Ability::EquipWith(x) => match &x.text {
            Some(text) => i18n::card_text(text),
            None => tr!("ability-equip-plain"),
        },
        Ability::EquipQuality { cost, filter } => tr!(
            "ability-equip-quality",
            what = describe_filter(filter),
            cost = cost.to_string()
        ),
        Ability::Cycling {
            cost,
            typecycling: Some(t),
            ..
        } => tr!(
            "ability-typecycling",
            kind = Arg::Text(i18n::subtype(&t.to_string())),
            cost = cost.to_string()
        ),
        // Rule 702.29a: a cost that isn't only mana.
        Ability::Cycling { cost, other, .. } if !other.is_empty() => {
            let mut all = vec![];
            if !cost.symbols.is_empty() {
                all.push(Cost::Mana(cost.clone()));
            }
            all.extend(other.iter().cloned());
            tr!("ability-cycling-with", other = costs_list(&all))
        }
        Ability::Cycling { cost, .. } => tr!("ability-cycling", cost = cost.to_string()),
        Ability::Station => tr!("ability-station"),
        Ability::Reconfigure { cost, other, .. } => {
            crate::mechanics::reconfigure::describe(cost, other)
        }
        Ability::Embalm(c) => tr!("ability-embalm", cost = c.to_string()),
        Ability::Eternalize { cost, other, .. } if other.is_empty() => {
            tr!("ability-eternalize", cost = cost.to_string())
        }
        Ability::Eternalize { cost, other, .. } => tr!(
            "ability-eternalize-with",
            cost = cost.to_string(),
            other = costs_list(other)
        ),
        Ability::Encore(c) => tr!("ability-encore", cost = c.to_string()),
        Ability::Unearth(c) => tr!("ability-unearth", cost = c.to_string()),
        Ability::UnearthWith(costs) => tr!("ability-unearth-with", costs = costs_list(costs)),
        Ability::Scavenge(c) => tr!("ability-scavenge", cost = c.to_string()),
        Ability::Craft(c) => i18n::card_text(&c.text()),
        Ability::Ninjutsu(c) => tr!("ability-ninjutsu", cost = c.to_string()),
        Ability::CommanderNinjutsu(c) => {
            tr!("ability-commander-ninjutsu", cost = c.to_string())
        }
        Ability::Impending { count, cost } => {
            tr!("ability-impending", count = *count, cost = cost.to_string())
        }
        Ability::Bestow { cost, additional } if additional.is_empty() => {
            tr!("ability-bestow", cost = cost.to_string())
        }
        Ability::Bestow { cost, additional } => tr!(
            "ability-bestow-with",
            costs = comma_list(
                std::iter::once(cost.to_string())
                    .chain(describe_costs(additional))
                    .collect()
            )
        ),
        Ability::Mutate(cost) => tr!("ability-mutate", cost = cost.to_string()),
        Ability::Teamwork(n) => tr!("ability-teamwork", count = *n),
        Ability::Toxic(n) => tr!("ability-toxic", count = *n),
        Ability::Landwalk(f) => tr!("ability-landwalk", land = describe_filter(f)),
        Ability::BandsWithOther(f) => {
            tr!("ability-bands-with-other", what = describe_filter_plural(f))
        }
        Ability::Enchant(f) => tr!("ability-enchant", what = describe_filter(f)),
        Ability::EnchantPlayer(_) => tr!("ability-enchant-player"),
        // The oracle text the card gives it, or its costs and effect.
        Ability::Activated(x) => match &x.text {
            Some(text) => i18n::card_text(text),
            None => tr!(
                "ability-costs-effect",
                costs = costs_list(&x.costs),
                effect = short(&x.effect)
            ),
        },
        Ability::Triggered(t) => match &t.text {
            Some(text) => i18n::card_text(text),
            None => tr!("ability-triggered", effect = short(&t.effect)),
        },
        Ability::Static(_) => tr!("ability-static"),
        Ability::Spell(sp) => {
            if sp.modes.is_empty() {
                short(&sp.effect)
            } else {
                let modes = sp
                    .modes
                    .iter()
                    .map(|m| short(&m.effect))
                    .rev()
                    .reduce(|rest, first| tr!("ability-mode-sep", first = first, rest = rest))
                    .unwrap_or_default();
                tr!("ability-spell-modes", modes = modes)
            }
        }
        Ability::AdditionalCost(_) => tr!("ability-additional-cost"),
        Ability::FlashbackAdditionalCost(_) => tr!("ability-flashback-additional-cost"),
        Ability::Affinity(_) => tr!("ability-affinity"),
        Ability::CostsLess { .. } => tr!("ability-costs-less"),
        Ability::HexproofFrom(f) => match keyword_quality(f) {
            Some(quality) => tr!("ability-hexproof-from", quality = quality),
            None => tr!("ability-hexproof-from-unsaid"),
        },
        Ability::HexproofFromAbilities => tr!("ability-hexproof-from-abilities"),
        Ability::CostsLessBy(_) => tr!("ability-costs-less-by"),
        Ability::CostsMoreBy(_) => tr!("ability-costs-more-by"),
        Ability::CostsLessMana { .. } => tr!("ability-costs-less-mana"),
        Ability::CostsMoreMana { .. } => tr!("ability-costs-more-mana"),
        Ability::AlternativeCost { .. } => tr!("ability-alternative-cost"),
        Ability::FlashIfPaying(_) => tr!("ability-flash-if-paying"),
        Ability::SpendOnlyColorOnX(_) => tr!("ability-spend-only-color-on-x"),
        Ability::SpendOnlyManaFrom(f) if f.is_nothing() => tr!("ability-cant-spend-mana"),
        Ability::SpendOnlyManaFrom(f) => tr!(
            "ability-spend-only-mana-from",
            sources = describe_filter_plural(f)
        ),
        Ability::ProtectionFrom(f) => match keyword_quality(f) {
            Some(quality) => tr!("ability-protection-from", quality = quality),
            None => tr!("ability-protection-from-unsaid"),
        },
        Ability::ProtectionKeepingAuras { .. } | Ability::ProtectionKeepingAttached { .. } => {
            tr!("ability-protection-keeping-auras")
        }
        Ability::CastFromGraveyardWithCosts(_) => tr!("ability-cast-from-graveyard-with-costs"),
        Ability::CastFromGraveyardIf(_) => tr!("ability-cast-from-graveyard-if"),
        Ability::MayCastThisFrom(FilterZone::Graveyard) => tr!("ability-cast-from-graveyard-if"),
        Ability::MayCastThisFrom(FilterZone::Command) => {
            tr!("ability-cast-from-command-zone")
        }
        Ability::MayCastThisFrom(_) => tr!("ability-cast-from-exile"),
        Ability::FlashIf(_) => tr!("ability-flash-if"),
        Ability::CastOnly(_) => tr!("ability-cast-only"),
        Ability::Plot(_) => tr!("ability-plot"),
        Ability::CastFromGraveyardUsing(_) => tr!("ability-cast-from-graveyard-using"),
        Ability::EquipCostsLess { .. } => tr!("ability-equip-costs-less"),
        Ability::Casualty(_) => tr!("ability-casualty"),
        Ability::CasualtyX { .. } => tr!("ability-casualty-x"),
        Ability::Conspire => tr!("ability-conspire"),
        Ability::Sneak(_) => tr!("ability-sneak"),
        Ability::RepeatableAdditionalCost(c) => {
            tr!("ability-repeatable-additional-cost", cost = c.to_string())
        }
        Ability::Squad(costs) => tr!("ability-squad", costs = costs_list(costs)),
        Ability::OptionalAdditionalCost(_) => tr!("ability-optional-additional-cost"),
        Ability::WebSlinging(_) => tr!("ability-web-slinging"),
        Ability::Gift { .. } => tr!("ability-gift"),
        Ability::Evoke(_) => tr!("ability-evoke"),
        Ability::Morph { .. } => tr!("ability-morph"),
        Ability::Disguise(_) => tr!("ability-disguise"),
        Ability::DisguiseCostsLess { .. } => tr!("ability-disguise-costs-less"),
    }
}

/// A cost in words ("{T}", "Sacrifice a creature", "Pay 2 life").
pub fn describe_cost(c: &Cost) -> String {
    if i18n::wordless() {
        return String::new();
    }
    match c {
        Cost::Tap => tr!("cost-tap-symbol"),
        Cost::Untap => tr!("cost-untap-symbol"),
        Cost::Mana(m) => m.to_string(),
        Cost::SacrificeThis => tr!("cost-sacrifice-this"),
        Cost::Loyalty(n) if *n > 0 => tr!("cost-loyalty-plus", count = *n),
        Cost::Loyalty(n) if *n < 0 => tr!("cost-loyalty-minus", count = -n),
        Cost::Loyalty(_) => tr!("cost-loyalty-zero"),
        Cost::LoyaltyMinusX => tr!("cost-loyalty-minus-x"),
        Cost::SacrificeMatching(f) => tr!("cost-sacrifice", what = describe_filter_a(f)),
        Cost::DiscardCard => tr!("cost-discard-a-card"),
        Cost::DiscardMatching(f) => tr!("cost-discard", what = describe_discarded(f, false)),
        // Rule 201.2: "with the same name".
        Cost::DiscardCards {
            filter,
            count,
            together,
        } => {
            let what = describe_discarded(filter, true);
            if together.contains(&crate::target::Together::Share(
                crate::target::SharedQuality::Name,
            )) {
                tr!("cost-discard-count-same-name", count = *count, what = what)
            } else {
                tr!("cost-discard-count", count = *count, what = what)
            }
        }
        Cost::DiscardThis => tr!("cost-discard-this"),
        Cost::DiscardHand => tr!("cost-discard-hand"),
        Cost::RevealHand => tr!("cost-reveal-hand"),
        Cost::DiscardX => tr!("cost-discard-x"),
        Cost::DiscardXMatching(f) => {
            tr!(
                "cost-discard-x-matching",
                what = describe_discarded(f, true)
            )
        }
        Cost::ReturnX(f) => tr!(
            "cost-return-x",
            what = describe_filter_plural(&f.clone().you_control())
        ),
        Cost::SacrificeX(f) => tr!("cost-sacrifice-x", what = describe_filter_plural(f)),
        Cost::DiscardAtRandom => tr!("cost-discard-a-card-at-random"),
        Cost::RevealFromHand(f) => {
            tr!("cost-reveal-from-hand", what = describe_discarded(f, false))
        }
        // Rule 105.2c: "that share a color".
        Cost::RevealCards {
            filter,
            count,
            together,
        } => {
            let what = describe_discarded(filter, true);
            let count = count_or_x(count);
            if together.contains(&crate::target::Together::Share(
                crate::target::SharedQuality::Color,
            )) {
                tr!(
                    "cost-reveal-count-sharing-a-color",
                    count = count,
                    what = what
                )
            } else {
                tr!("cost-reveal-count", count = count, what = what)
            }
        }
        Cost::RevealThis => tr!("cost-reveal-this"),
        Cost::RevealChosenCreatureType => tr!("cost-reveal-chosen-creature-type"),
        Cost::RevealChosenPlayer => tr!("cost-reveal-chosen-player"),
        Cost::RemoveCounters { counter, count } => tr!(
            "cost-remove-counters",
            counters = counters_in_words(*count, counter)
        ),
        Cost::PutCounter { counter, count } => tr!(
            "cost-put-counters",
            counters = counters_in_words(*count, counter)
        ),
        Cost::ExileThis => tr!("cost-exile-this"),
        Cost::ExileThisFromHand => tr!("cost-exile-this-from-hand"),
        Cost::ReturnThisToHand => tr!("cost-return-this"),
        Cost::PutThisOnBottomOfLibrary => tr!("cost-put-this-on-bottom"),
        Cost::Mill(n) => tr!("cost-mill", count = *n),
        Cost::RollDie { sides } => tr!("cost-roll-die", sides = *sides),
        Cost::ExileTopOfLibrary(n) => tr!("cost-exile-top", count = *n),
        Cost::DiscardXAtRandom => tr!("cost-discard-x-at-random"),
        Cost::DiscardCardsAtRandom(n) => tr!("resolution-discard-at-random", count = *n),
        Cost::OpponentGainsLife(n) => tr!("cost-opponent-gains-life", count = *n),
        Cost::Unattach(f) => tr!("cost-unattach", what = describe_filter_a(f)),
        // Rule 602.2b: "that share a creature type".
        Cost::TapMatching {
            filter,
            count,
            together,
        } if together.contains(&crate::target::Together::Share(
            crate::target::SharedQuality::CreatureType,
        )) =>
        {
            tr!(
                "cost-tap-untapped-sharing-a-creature-type",
                count = *count,
                what = untapped_filter_plural(filter)
            )
        }
        Cost::TapMatching {
            filter, count: 1, ..
        } => {
            tr!("cost-tap-an-untapped", what = an_untapped_filter(filter))
        }
        Cost::TapMatching { filter, count, .. } => tr!(
            "cost-tap-untapped",
            count = *count,
            what = untapped_filter_plural(filter)
        ),
        Cost::TapAnyNumber(filter) => {
            tr!("cost-tap-any-number", what = untapped_filter_plural(filter))
        }
        Cost::TapTotalPower { filter, power } => tr!(
            "cost-tap-total-power",
            what = untapped_filter_plural(filter),
            power = *power
        ),
        Cost::TapOrPay { filter, mana } => tr!(
            "cost-tap-or-pay",
            what = an_untapped_filter(filter),
            mana = mana.to_string()
        ),
        Cost::ReturnMatching {
            filter: f,
            count: 1,
        } => tr!(
            "cost-return",
            what = describe_filter_a(&f.clone().you_control())
        ),
        Cost::ReturnMatching { filter: f, count } => tr!(
            "cost-return-count",
            count = *count,
            what = describe_filter_plural(&f.clone().you_control())
        ),
        Cost::PutIntoGraveyard {
            filter: f,
            count: 1,
            to: crate::effect::CardDestination::TopOfLibrary,
        } => tr!("cost-put-on-top", what = describe_filter_a(f)),
        Cost::PutIntoGraveyard {
            filter: f,
            count,
            to: crate::effect::CardDestination::TopOfLibrary,
        } => tr!(
            "cost-put-on-top-count",
            count = *count,
            what = describe_filter_plural(f)
        ),
        Cost::PutIntoGraveyard {
            filter: f,
            count: 1,
            to: crate::effect::CardDestination::BottomOfLibraryAnyOrder,
        } => tr!("cost-put-on-bottom", what = describe_filter_a(f)),
        Cost::PutIntoGraveyard {
            filter: f,
            count,
            to: crate::effect::CardDestination::BottomOfLibraryAnyOrder,
        } => tr!(
            "cost-put-on-bottom-count",
            count = *count,
            what = describe_filter_plural(f)
        ),
        Cost::PutIntoGraveyard {
            filter: f,
            count: 1,
            ..
        } => tr!("cost-put-into-graveyard", what = describe_filter_a(f)),
        Cost::PutIntoGraveyard {
            filter: f, count, ..
        } => tr!(
            "cost-put-into-graveyard-count",
            count = *count,
            what = describe_filter_plural(f)
        ),
        Cost::ManaCostOf(what) => tr!("cost-mana-cost-of", what = describe_objects(what)),
        Cost::ExileMatching(f) => tr!("cost-exile", what = describe_filter_a(f)),
        Cost::ExilePayingItsManaCost(f) => {
            tr!(
                "cost-exile-paying-its-mana-cost",
                what = describe_filter_a(f)
            )
        }
        Cost::Crew(n) => tr!("cost-crew", count = *n),
        Cost::Saddle(n) => tr!("cost-saddle", count = *n),
        Cost::Waterbend(m) => tr!("cost-waterbend", mana = m.to_string()),
        Cost::PayLife(n) => tr!("cost-pay-life", count = *n),
        Cost::PayEnergy(n) => tr!("cost-pay-energy", energy = energy_symbols(*n)),
        Cost::PayEnergyAmount(Amount::Fixed(n)) => {
            tr!(
                "cost-pay-energy",
                energy = energy_symbols((*n).max(0) as u32)
            )
        }
        Cost::PayEnergyAmount(Amount::X) => tr!("cost-pay-x-energy"),
        Cost::PayEnergyAmount(Amount::Quantity {
            of: Objects::This,
            what: crate::effect::Quantity::ManaValue,
        }) => tr!("cost-pay-energy-its-mana-value"),
        Cost::PayEnergyAmount(_) => tr!("cost-pay-energy-amount"),
        Cost::PayXLife => tr!("cost-pay-x-life"),
        Cost::Blight(n) => tr!("cost-blight", count = *n),
        Cost::ExertThis => tr!("cost-exert-this"),
        Cost::Forage => tr!("cost-forage"),
        Cost::ForageOrPay { mana } => tr!("cost-forage-or-pay", mana = mana.to_string()),
        Cost::CollectEvidence(amount) => tr!(
            "cost-collect-evidence",
            amount = describe_evidence_amount(amount)
        ),
        // Rule 118.8: "A, B, or C".
        Cost::OneOf(options) => {
            let words: Vec<String> = options
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    let d = describe_cost(c);
                    if i == 0 { d } else { uncapitalized(&d) }
                })
                .collect();
            match words.as_slice() {
                [] => String::new(),
                [one] => one.clone(),
                [a, b] => tr!("list-or", first = a.clone(), last = b.clone()),
                [rest @ .., last] => tr!(
                    "list-or-serial",
                    first = comma_list(rest.to_vec()),
                    last = last.clone()
                ),
            }
        }
        Cost::UntapMatching { filter, count: 1 } => {
            tr!("cost-untap-a-tapped", what = tapped_filter(filter, false))
        }
        Cost::UntapMatching { filter, count } => tr!(
            "cost-untap-tapped",
            count = *count,
            what = tapped_filter(filter, true)
        ),
        Cost::RemoveCountersFrom { .. } => tr!("cost-remove-counters-from"),
        Cost::RemoveXCounters(_) => tr!("cost-remove-x-counters"),
        Cost::TapXMatching(_) => tr!("cost-tap-x"),
        Cost::SacrificeOrPay { .. } => tr!("cost-sacrifice-or-pay"),
        Cost::ExileOrPay { .. } => tr!("cost-exile-or-pay"),
        Cost::MayTapCreaturesForMana => tr!("cost-may-tap-creatures-for-mana"),
        Cost::PayLifeAmount(_) | Cost::PayLifeForCommanderColors => tr!("cost-pay-life-amount"),
        Cost::SacrificeAll(_) => tr!("cost-sacrifice-all"),
        Cost::BeholdOrPay { .. } => tr!("cost-behold-or-pay"),
        Cost::Behold { .. } => tr!("cost-behold"),
        // "Exile N [cards]" (`Cost::exile_cards`).
        Cost::ExileAnyNumber { filter, together } => match together.as_slice() {
            [
                crate::target::Together::AtLeast(Amount::Fixed(n)),
                crate::target::Together::AtMost(Amount::Fixed(m)),
            ] if n == m => {
                if *n == 1 {
                    tr!("cost-exile", what = describe_filter_a(filter))
                } else {
                    tr!(
                        "cost-exile-count",
                        count = *n,
                        what = describe_filter_plural(filter)
                    )
                }
            }
            _ => tr!("cost-exile-any-number"),
        },
        // "Sacrifice N [permanents]" (`Cost::sacrifice_permanents`).
        Cost::SacrificeAnyNumber {
            filter,
            min: Amount::Fixed(n),
            together,
        } if *n > 1 && *together == [crate::target::Together::AtMost(Amount::Fixed(*n))] => tr!(
            "cost-sacrifice-count",
            count = *n,
            what = describe_filter_plural(filter)
        ),
        Cost::SacrificeAnyNumber { .. } => tr!("cost-sacrifice-any-number"),
        Cost::ChooseObject(_) => tr!("cost-choose-object"),
        Cost::ChooseCreatureType => tr!("cost-choose-creature-type"),
        Cost::BlightX { .. } => tr!("cost-blight-x"),
        Cost::ChooseX { min, max } => tr!("cost-choose-number", min = *min, max = *max),
        Cost::DiscardOrPay { .. } => tr!("cost-discard-or-pay"),
        Cost::LifeOrPay { .. } => tr!("cost-life-or-pay"),
        Cost::DiscardOrLife { .. } => tr!("cost-discard-or-life"),
        Cost::SacrificeOrDiscard { .. } => tr!("cost-sacrifice-or-discard"),
        Cost::BlightOrPay { .. } => tr!("cost-blight-or-pay"),
    }
}

/// A cost's count as printed: the number, or "X" (rule 107.3a) for one
/// announced as it's paid.
pub(crate) fn count_or_x(count: &Amount) -> Arg {
    match count {
        Amount::Fixed(n) => Arg::from((*n).max(0)),
        _ => Arg::Text("X".to_string()),
    }
}

/// A kind of counter as the rules text names it: "+1/+1", "oil".
pub fn counter_name(counter: &CounterKind) -> String {
    match counter {
        CounterKind::PlusOnePlusOne => tr!("counter-plus-one"),
        CounterKind::MinusOneMinusOne => tr!("counter-minus-one"),
        CounterKind::Loyalty => tr!("counter-loyalty"),
        CounterKind::Named(name) => named_counter(name),
    }
}

/// Whether the named counter kind has its words in the catalog (its
/// message `counter-<name>`): a card naming a counter kind without one
/// can't show it (`tests/cards/card_data.rs` checks every card's).
pub fn named_counter_has_message(name: &str) -> bool {
    i18n::try_message(&named_counter_key(name), &[]).is_some()
}

/// A named counter kind ("oil", "charge"): its message
/// `counter-<name>` ("+" as "plus", "-" as "minus", other
/// punctuation as "-").
fn named_counter(name: &str) -> String {
    let key = named_counter_key(name);
    i18n::try_message(&key, &[]).unwrap_or_else(|| {
        debug_assert!(false, "no message {key:?} for the counter kind {name:?}");
        name.to_string()
    })
}

/// The message id of a named counter kind, `counter-<name>`.
pub(crate) fn named_counter_key(name: &str) -> String {
    let mut key = String::from("counter-");
    for c in name.to_lowercase().chars() {
        match c {
            c if c.is_alphanumeric() => key.push(c),
            '+' => key.push_str("plus"),
            '-' => key.push_str("minus"),
            _ => key.push('-'),
        }
    }
    key
}

/// "a +1/+1 counter", "2 charge counters".
pub fn counters_in_words(count: u32, counter: &CounterKind) -> String {
    tr!("counters", count = count, counter = counter_name(counter))
}

/// `text` with its first letter lowercase, for a keyword or ability
/// described on its own ("Flying") put inside a phrase ("with flying").
pub fn uncapitalized(text: &str) -> String {
    match first_letter(text) {
        Some(at) => {
            let c = text[at..].chars().next().expect("a letter");
            format!(
                "{}{}{}",
                &text[..at],
                c.to_lowercase(),
                &text[at + c.len_utf8()..]
            )
        }
        None => text.to_string(),
    }
}

/// `text` with its first letter uppercase, for words that begin a sentence
/// or a label.
pub fn capitalized(text: &str) -> String {
    match first_letter(text) {
        Some(at) => {
            let c = text[at..].chars().next().expect("a letter");
            format!(
                "{}{}{}",
                &text[..at],
                c.to_uppercase(),
                &text[at + c.len_utf8()..]
            )
        }
        None => text.to_string(),
    }
}

/// Where `text`'s first character is, past the marks of `i18n::marking_words`.
fn first_letter(text: &str) -> Option<usize> {
    text.char_indices()
        .find(|(_, c)| !matches!(c, '⟦' | '⟧'))
        .map(|(i, _)| i)
}

/// A mana ability in words: the oracle text the card gives it, or its
/// costs and the mana it adds ("{T}: Add {G}.").
pub fn describe_mana_ability(a: &ActivatedAbility) -> String {
    if i18n::wordless() {
        return String::new();
    }
    if let Some(text) = &a.text {
        return i18n::card_text(text);
    }
    tr!(
        "ability-mana-costs-effect",
        costs = costs_list(&a.costs),
        effect = short(&a.effect)
    )
}

/// A mana type's symbol ("{G}").
fn mana_symbol(t: ManaType) -> &'static str {
    match t {
        ManaType::White => "{W}",
        ManaType::Blue => "{U}",
        ManaType::Black => "{B}",
        ManaType::Red => "{R}",
        ManaType::Green => "{G}",
        ManaType::Colorless => "{C}",
    }
}

/// The mana an effect adds, in words ("{G}{G}", "one mana of any color").
fn describe_mana(produce: &ManaProduce) -> String {
    match produce {
        ManaProduce::Fixed(mana) => mana.iter().map(|t| mana_symbol(*t)).collect(),
        ManaProduce::Choice { options, count } => {
            let any = options.len() >= 5;
            let one = if any {
                tr!("mana-any-color")
            } else {
                options
                    .iter()
                    .map(|t| mana_symbol(*t).to_string())
                    .reduce(|a, b| tr!("mana-or", first = a, second = b))
                    .unwrap_or_default()
            };
            if *count == 1 && any {
                tr!("mana-one-of-any-color")
            } else if any {
                tr!("mana-any-one-color", count = *count)
            } else if *count == 1 {
                one
            } else {
                tr!("mana-times", count = *count, mana = one)
            }
        }
        ManaProduce::AnyCombination { .. } => tr!("mana-any-combination"),
        _ => tr!("mana-some"),
    }
}

/// What an `Objects` denotes, in words.
fn describe_objects(o: &Objects) -> String {
    match o {
        Objects::This => tr!("effect-this"),
        Objects::Target(_) | Objects::EachTarget if UNTARGETED.get() => tr!("effect-it"),
        Objects::Target(_) | Objects::EachTarget => tr!("effect-target"),
        Objects::Attached => tr!("filter-attached"),
        // This permanent itself, while it's there.
        Objects::Matching(f) if *f == ObjectFilter::attached_self() => tr!("effect-this"),
        Objects::Matching(f) => tr!("effect-each", what = describe_filter(f)),
        _ => tr!("effect-it"),
    }
}

/// A player reference in words, as the subject of a sentence.
fn describe_player(p: &PlayerRef) -> String {
    match p {
        PlayerRef::Controller => tr!("player-ref-you"),
        PlayerRef::Target(_) => tr!("player-ref-target"),
        PlayerRef::EachOpponent => tr!("player-ref-each-opponent"),
        PlayerRef::EachPlayer => tr!("player-ref-each-player"),
        PlayerRef::DefendingPlayer => tr!("player-ref-defending"),
        _ => tr!("player-ref-that-player"),
    }
}

/// A number in words: the number, or "X" for an amount computed as the
/// effect resolves.
fn describe_amount(a: &Amount) -> String {
    match a {
        Amount::Fixed(n) => n.to_string(),
        _ => "X".into(),
    }
}

/// "+2", "-1", "+X".
fn signed(a: &Amount) -> String {
    match a {
        Amount::Fixed(n) if *n < 0 => n.to_string(),
        Amount::Fixed(n) => format!("+{n}"),
        _ => "+X".into(),
    }
}

/// An amount as a message value: a number (picking plural forms) or "X".
pub(crate) fn amount_arg(a: &Amount) -> Arg {
    match a {
        Amount::Fixed(n) => Arg::from(*n),
        _ => Arg::Text("X".into()),
    }
}

/// "a card", "2 cards".
fn cards(a: &Amount) -> String {
    i18n::message("effect-cards", &[("count", amount_arg(a))])
}

/// A direction around the table, in a word: "left" or "right".
pub(crate) fn direction_word(direction: crate::object::Direction) -> String {
    match direction {
        crate::object::Direction::Left => tr!("effect-direction-left"),
        crate::object::Direction::Right => tr!("effect-direction-right"),
    }
}

/// Whether an effect only notes something for the instructions after it.
fn only_notes(e: &Effect) -> bool {
    match e {
        Effect::If {
            then,
            otherwise: None,
            ..
        } => only_notes(then),
        _ => matches!(
            e,
            Effect::BindPlayer(_)
                | Effect::WhatTheyChose(_)
                | Effect::Known(_)
                | Effect::StartNaming
                | Effect::Name(_)
                | Effect::JoinName(_)
                | Effect::Call { .. }
                | Effect::CallAmount { .. }
                | Effect::LastMovedAre(_)
                | Effect::LastChosenAre(_)
                | Effect::TrackedAre(_)
                | Effect::PaidForCostAre(_)
                | Effect::LastSacrificedIs(_)
        ),
    }
}

/// An effect in a few words, for labels with no oracle text to show: the
/// common effects spelled out, any other generically. A best effort, not a
/// full rendering of the effect.
pub fn describe_effect(e: &Effect) -> String {
    if i18n::wordless() {
        return String::new();
    }
    use crate::state::ContinuousEffectKind as K;
    match e {
        Effect::Sequence(v) if v.is_empty() => tr!("effect-nothing"),
        // What a delayed or reflexive trigger remembers of its creation is
        // no instruction.
        Effect::Sequence(v) => v
            .iter()
            .filter(|e| !only_notes(e))
            .map(describe_effect)
            .reduce(|first, then| tr!("effect-then", first = first, then = then))
            .unwrap_or_default(),
        Effect::If { then, .. } => tr!("effect-if-able", effect = describe_effect(then)),
        Effect::OnceAllHaveChosen(effect) => describe_effect(effect),
        Effect::Optional { effect } => tr!("effect-you-may", effect = describe_effect(effect)),
        // Rule 608.2c: "repeat this process".
        Effect::Process(effect) => describe_effect(effect),
        Effect::Worded { text, .. } => crate::i18n::card_text(text),
        Effect::MayRepeat { effect, .. } => {
            tr!("effect-repeat-process", effect = describe_effect(effect))
        }
        Effect::ChooseKind { kind, .. } => describe_discarded(kind, false),
        Effect::Guess {
            yes,
            about: Some(kind),
            ..
        } => {
            let kind = describe_discarded(kind, false);
            if *yes {
                tr!("effect-guess-kind", kind = kind)
            } else {
                tr!("effect-guess-not-kind", kind = kind)
            }
        }
        Effect::Guess { yes, .. } => {
            if *yes {
                tr!("effect-guess-yes")
            } else {
                tr!("effect-guess-no")
            }
        }
        Effect::KeepCoin { up, called } => match (called, up) {
            (true, true) => tr!("effect-keep-won-flip"),
            (true, false) => tr!("effect-keep-lost-flip"),
            (false, true) => tr!("effect-keep-heads"),
            (false, false) => tr!("effect-keep-tails"),
        },
        // The name is the state's to say (`describe_card_option`).
        Effect::CastCopyOfCard { .. }
        | Effect::CastCopyOfCardNotYetChosen { .. }
        | Effect::CastCopyInExile(_)
        | Effect::CastCopyOfNotedCard => tr!("effect-copy-a-card"),
        // Rule 608.2d: "choose left or right".
        Effect::ChooseDirection => tr!("effect-choose-direction"),
        Effect::DirectionChosen(direction) => direction_word(*direction),
        Effect::ChoiceOf(options) => tr!(
            "effect-choose",
            options = options
                .iter()
                .map(describe_effect)
                .reduce(|first, second| tr!("effect-or", first = first, second = second))
                .unwrap_or_default()
        ),
        Effect::DealDamage { to, amount, .. } => {
            let to = match to {
                DamageTo::Target(_)
                | DamageTo::That(_)
                | DamageTo::EachTarget
                | DamageTo::EachTargetFrom(_) => {
                    tr!("effect-the-target")
                }
                DamageTo::Players(p) => describe_player(p),
                DamageTo::Each(f) => tr!("effect-each", what = describe_filter(f)),
                _ => tr!("effect-it"),
            };
            tr!(
                "effect-deal-damage",
                amount = describe_amount(amount),
                to = to
            )
        }
        Effect::GainLife { player, amount } => match player {
            PlayerRef::Controller => tr!("effect-gain-life-you", amount = describe_amount(amount)),
            p => tr!(
                "effect-gain-life",
                player = describe_player(p),
                amount = describe_amount(amount)
            ),
        },
        Effect::LoseLife { player, amount } => match player {
            PlayerRef::Controller => tr!("effect-lose-life-you", amount = describe_amount(amount)),
            p => tr!(
                "effect-lose-life",
                player = describe_player(p),
                amount = describe_amount(amount)
            ),
        },
        Effect::DrawCards { player, count } => match player {
            PlayerRef::Controller => tr!("effect-draw-you", cards = cards(count)),
            p => tr!(
                "effect-draw",
                player = describe_player(p),
                cards = cards(count)
            ),
        },
        Effect::Discard {
            player,
            count: None,
        } => match player {
            PlayerRef::Controller => tr!("effect-discard-hand-you"),
            p => tr!("effect-discard-hand", player = describe_player(p)),
        },
        Effect::Discard {
            player,
            count: Some(count),
        } => match player {
            PlayerRef::Controller => tr!("effect-discard-you", cards = cards(count)),
            p => tr!(
                "effect-discard",
                player = describe_player(p),
                cards = cards(count)
            ),
        },
        Effect::Mill { player, count } => match player {
            PlayerRef::Controller => tr!("effect-mill-you", cards = cards(count)),
            p => tr!(
                "effect-mill",
                player = describe_player(p),
                cards = cards(count)
            ),
        },
        Effect::Scry(n) => tr!("effect-scry", amount = describe_amount(n)),
        Effect::Fateseal { amount, .. } => tr!("effect-fateseal", amount = describe_amount(amount)),
        // Rule 706.
        Effect::RollDie(die) => match &die.count {
            None => tr!("effect-roll-die", sides = die.sides),
            Some(count) => tr!(
                "effect-roll-dice",
                count = describe_amount(count),
                sides = die.sides
            ),
        },
        Effect::KeepResult { that, other, .. } => {
            tr!("effect-keep-result", that = *that, other = *other)
        }
        Effect::RollAgain => tr!("effect-roll-again"),
        Effect::RerollStoredResults => tr!("effect-reroll-stored-results"),
        Effect::Venture => tr!("effect-venture"),
        Effect::VentureIntoUndercity => tr!("effect-venture-into-undercity"),
        Effect::BecomeMonarch(PlayerRef::Controller) => tr!("effect-become-monarch-you"),
        Effect::BecomeMonarch(who) => {
            tr!("effect-become-monarch", player = describe_player(who))
        }
        Effect::TakeInitiative(PlayerRef::Controller) => tr!("effect-take-initiative-you"),
        Effect::TakeInitiative(who) => {
            tr!("effect-take-initiative", player = describe_player(who))
        }
        Effect::Surveil(n) => tr!("effect-surveil", amount = describe_amount(n)),
        Effect::Adapt(n) => tr!("effect-adapt", amount = *n),
        Effect::NextAdaptIgnoresCounters(what) => {
            tr!(
                "effect-next-adapt-ignores-counters",
                what = describe_objects(what)
            )
        }
        Effect::Destroy(o) => tr!("effect-destroy", what = describe_objects(o)),
        Effect::Exile { what, .. }
        | Effect::ExileUntilLeaves { what, .. }
        | Effect::ExileUntilEvent { what, .. } => {
            tr!("effect-exile", what = describe_objects(what))
        }
        Effect::Sacrifice { what, player } => match player {
            Some(PlayerRef::Controller) => {
                tr!("effect-sacrifice-you", what = describe_objects(what))
            }
            Some(p) => tr!(
                "effect-sacrifice",
                player = describe_player(p),
                what = describe_objects(what)
            ),
            None => tr!(
                "effect-controller-sacrifices",
                what = describe_objects(what)
            ),
        },
        Effect::Tap(o) => tr!("effect-tap", what = describe_objects(o)),
        Effect::Untap(o) => tr!("effect-untap", what = describe_objects(o)),
        Effect::TapAndUntap { tap, untap } => tr!(
            "effect-tap-and-untap",
            tapped = describe_objects(tap),
            untapped = describe_objects(untap)
        ),
        Effect::PutIntoCommandZone(o) => {
            tr!("effect-put-into-command-zone", what = describe_objects(o))
        }
        Effect::ReturnToHand(o) => tr!("effect-return-to-hand", what = describe_objects(o)),
        // Rule 701.48a.
        Effect::Learn => tr!("effect-learn"),
        Effect::PutOntoBattlefield { what, .. } => {
            tr!(
                "effect-put-onto-battlefield-what",
                what = describe_objects(what)
            )
        }
        // What the effect does, in whatever context it runs.
        Effect::InContext { effect, .. } => describe_effect(effect),
        Effect::PerformedBy { effect, .. } => describe_effect(effect),
        Effect::TurnFaceUp(o) => tr!("effect-turn-face-up", what = describe_objects(o)),
        Effect::TurnFaceDown(o) | Effect::TurnFaceDownAs { what: o, .. } => {
            tr!("effect-turn-face-down", what = describe_objects(o))
        }
        Effect::Flip(o) => tr!("effect-flip", what = describe_objects(o)),
        Effect::PutOntoBattlefieldFlipped(o) => {
            tr!("effect-return-flipped", what = describe_objects(o))
        }
        Effect::Convert(o) => tr!("effect-convert", what = describe_objects(o)),
        Effect::Transform(o) => tr!("effect-transform", what = describe_objects(o)),
        Effect::Meld { partner, tapped } => {
            if *tapped {
                tr!("effect-meld-tapped", what = describe_objects(partner))
            } else {
                tr!("effect-meld", what = describe_objects(partner))
            }
        }
        Effect::Counter { .. } => tr!("effect-counter"),
        // Rule 701.38d.
        Effect::Vote { .. } => tr!("effect-vote-again"),
        Effect::CounterInstead {
            to: crate::effect::CounteredDestination::TopOfLibrary,
            ..
        } => tr!("effect-counter-to-library-top"),
        Effect::CounterInstead {
            to: crate::effect::CounteredDestination::BottomOfLibrary,
            ..
        } => tr!("effect-counter-to-library-bottom"),
        Effect::Pump {
            what,
            power,
            toughness,
        } => tr!(
            "effect-pump",
            what = describe_objects(what),
            power = signed(power),
            toughness = signed(toughness)
        ),
        // "[It] can't block this turn" (`Effect::restrict`).
        Effect::GrantPlayerAbilities {
            abilities,
            about: Some(what),
            ..
        } if let [Ability::Static(StaticAbility::Restriction { restriction, .. })] =
            abilities.as_slice() =>
        {
            describe_restricted(describe_objects(what), restriction)
        }
        // "[Creatures ...] can't block this turn", about every such one.
        Effect::GrantPlayerAbilities {
            abilities,
            about: None,
            ..
        } if let [
            Ability::Static(StaticAbility::Restriction {
                filter,
                restriction,
            }),
        ] = abilities.as_slice() =>
        {
            describe_restricted(describe_filter_plural(filter), restriction)
        }
        Effect::Continuous {
            what,
            kind,
            until_end_of_turn,
        } => {
            let what = describe_objects(what);
            let change = match kind {
                K::ModifyPowerToughness { power, toughness } => tr!(
                    "effect-gets",
                    what = what,
                    power = signed(&Amount::Fixed(*power)),
                    toughness = signed(&Amount::Fixed(*toughness))
                ),
                K::GainAbility(a) => tr!(
                    "effect-gains",
                    what = what,
                    ability = uncapitalized(&describe_ability(a))
                ),
                K::Characteristics(c) => describe_characteristics(what, c),
                _ => tr!("effect-changes", what = what),
            };
            if *until_end_of_turn {
                tr!("effect-until-end-of-turn", effect = change)
            } else {
                change
            }
        }
        Effect::PutCounters { on, counter, count } => {
            let counters = i18n::message(
                "counters",
                &[
                    ("count", amount_arg(count)),
                    ("counter", Arg::Text(counter_name(counter))),
                ],
            );
            tr!(
                "effect-put-counters",
                counters = counters,
                what = describe_objects(on)
            )
        }
        // Rule 122.1: "remove a +1/+1 counter from target".
        Effect::RemoveCounters {
            from,
            counter,
            count,
        } => {
            let counters = i18n::message(
                "counters",
                &[
                    ("count", amount_arg(count)),
                    ("counter", Arg::Text(counter_name(counter))),
                ],
            );
            tr!(
                "effect-remove-counters",
                counters = counters,
                what = describe_objects(from)
            )
        }
        Effect::CreateTokens {
            token,
            count,
            attached_to,
            ..
        } => {
            let tokens = tokens_in_words(token, count);
            match attached_to {
                Some(on) => tr!(
                    "effect-create-attached",
                    tokens = tokens,
                    what = match on {
                        EntersAttachedTo::Object(on) => describe_objects(on),
                        EntersAttachedTo::Player(who) => describe_player(who),
                    }
                ),
                None => tr!("effect-create", tokens = tokens),
            }
        }
        // Rule 111.1: "create a Soldier token and a Knight token".
        Effect::CreateTogether(parts) => {
            let parts: Vec<&Effect> = parts.iter().map(|e| e.named_part().0).collect();
            let tokens: Option<Vec<String>> = parts
                .iter()
                .map(|e| match e {
                    Effect::CreateTokens {
                        token,
                        count,
                        attached_to: None,
                        ..
                    } => Some(tokens_in_words(token, count)),
                    _ => None,
                })
                .collect();
            match tokens {
                Some(tokens) => tr!("effect-create", tokens = and_list(&tokens)),
                None => and_list(&parts.into_iter().map(describe_effect).collect::<Vec<_>>()),
            }
        }
        Effect::ProduceMana { mana, .. } => tr!("effect-add", mana = describe_mana(mana)),
        // Rule 106.4: "[player] adds ...".
        Effect::OneByOne { doing, .. } => describe_effect(doing),
        Effect::ForEachPlayer { players, effect }
            if matches!(**effect, Effect::ProduceMana { .. }) =>
        {
            match (&**effect, players) {
                (Effect::ProduceMana { mana, .. }, p) if *p != PlayerRef::Controller => tr!(
                    "effect-player-adds",
                    player = describe_player(p),
                    mana = describe_mana(mana)
                ),
                _ => describe_effect(effect),
            }
        }
        // Rule 701.23a: "search your library for a basic land card, put it
        // into your hand, then shuffle".
        Effect::Search {
            filter,
            max,
            destination,
            shuffle,
            ..
        } => {
            use crate::effect::CardDestination as D;
            let one = matches!(max, Amount::Fixed(1));
            let (another, words) = filter_phrase(
                filter,
                Phrase {
                    plural: !one,
                    without_zone: true,
                    ..Phrase::default()
                },
            );
            let what = if one {
                with_article(&with_another(another, false, words))
            } else {
                tr!(
                    "effect-search-up-to",
                    count = describe_amount(max),
                    what = with_another(another, true, words)
                )
            };
            let n = count(!one);
            let put = match destination {
                D::Hand => Some(tr!("effect-put-into-hand", count = n)),
                D::Battlefield => Some(tr!("effect-put-onto-battlefield", count = n)),
                D::BattlefieldTapped => Some(tr!("effect-put-onto-battlefield-tapped", count = n)),
                D::Graveyard => Some(tr!("effect-put-into-graveyard", count = n)),
                D::Exile | D::ExileWithSource | D::ExileFaceDown => {
                    Some(tr!("effect-exile-it", count = n))
                }
                D::TopOfLibrary => Some(tr!("effect-put-on-top", count = n)),
                _ => None,
            };
            match (put, *shuffle) {
                (None, false) => tr!("effect-search", what = what),
                (None, true) => tr!("effect-search-shuffle", what = what),
                (Some(then), false) => tr!("effect-search-then", what = what, then = then),
                (Some(then), true) => {
                    tr!("effect-search-then-shuffle", what = what, then = then)
                }
            }
        }
        // (Said only when there's nothing more to it.)
        Effect::CastIfAble {
            what: what @ (Objects::Target(_) | Objects::This),
            player,
            free,
            optional: true,
            exiled_instead_of_graveyard: false,
            cost: None,
            any_mana: false,
            less: 0,
            transformed: false,
            face_down: false,
            spell_max_mana_value: None,
            spells: None,
        } => {
            let (player, what) = (describe_player(player), describe_objects(what));
            match free {
                true => tr!("effect-may-cast-free", player = player, what = what),
                false => tr!("effect-may-cast", player = player, what = what),
            }
        }
        // Rule 702.185a.
        Effect::WarpExile(what) => tr!("effect-warp-exile", what = describe_objects(what)),
        _ => {
            UNWORDED.set(true);
            tr!("effect-other")
        }
    }
}

thread_local! {
    /// Whether an instruction [`describe_effect`] has no words for was
    /// described since [`in_full`] began.
    static UNWORDED: Cell<bool> = const { Cell::new(false) };
    /// Whether what's described has no targets of its own
    /// ([`about_it`]).
    static UNTARGETED: Cell<bool> = const { Cell::new(false) };
}

/// The words of an ability a spell or ability created, or of a delayed one
/// waiting (rule 603.7), unless it has `targets` of its own: what it was
/// made about is kept as a target is, but was never one, so it's "it".
pub(super) fn about_it(targets: bool, describe: impl FnOnce() -> String) -> String {
    let before = UNTARGETED.replace(!targets);
    let words = describe();
    UNTARGETED.set(before);
    words
}

/// What `describe` puts in words, if it has words for every instruction in
/// it. Otherwise the card's printed words say it (`queries::printed`), or
/// the card gives them itself (`Effect::Worded`).
pub fn in_full(describe: impl FnOnce() -> String) -> Option<String> {
    let before = UNWORDED.replace(false);
    let words = describe();
    let unworded = UNWORDED.replace(before);
    (!unworded).then_some(words)
}

/// "A Soldier token", "2 Soldier tokens".
fn tokens_in_words(token: &crate::card::CardDefinition, count: &Amount) -> String {
    i18n::message(
        "effect-tokens",
        &[
            ("count", amount_arg(count)),
            ("token", i18n::token_kind(token)),
        ],
    )
}

/// A change of characteristics in words, `what` its subject: "target
/// loses all abilities and becomes a blue Frog creature with base power and
/// toughness 1/1" (rules 613.1d-f, 613.4b), when it sets the card types;
/// otherwise "loses all abilities", or that it changes.
fn describe_characteristics(what: String, c: &crate::effect::CharacteristicChanges) -> String {
    let Some(types) = c.set_types.as_ref().filter(|t| !t.is_empty()) else {
        return if c.lose_all_abilities {
            tr!("effect-loses-all-abilities", what = what)
        } else {
            tr!("effect-changes", what = what)
        };
    };
    // Rule 613.1d-e: what it becomes, worded as a filter of the same types,
    // colors and subtypes ("a blue Frog creature").
    let mut kind = ObjectFilter::in_zone(FilterZone::Battlefield);
    for t in types {
        kind = kind.with(Predicate::Type(vec![*t]));
    }
    for color in c.set_colors.iter().flatten() {
        kind = kind.with(Predicate::Color(vec![*color]));
    }
    for subtype in c.set_subtypes.iter().flatten() {
        kind = kind.with(Predicate::Subtype(vec![subtype.clone()]));
    }
    let mut kind = describe_filter_a(&kind);
    // Rule 613.4b.
    if let Some((power, toughness)) = c.set_base_pt {
        kind = tr!(
            "effect-with-base-pt",
            kind = kind,
            power = power,
            toughness = toughness
        );
    }
    tr!(
        "effect-becomes",
        what = what,
        kind = kind,
        loses = if c.lose_all_abilities { "yes" } else { "no" }
    )
}

/// "[These objects] can't block until end of turn" (`Effect::restrict`).
fn describe_restricted(what: String, restriction: &Restriction) -> String {
    let change = match restriction {
        Restriction::CantBlock => tr!("effect-cant-block", what = what),
        Restriction::CantBeBlocked => tr!("effect-cant-be-blocked", what = what),
        Restriction::CantBeBlockedBy(blockers) => tr!(
            "effect-cant-be-blocked-by",
            what = what,
            blockers = describe_filter_plural(blockers)
        ),
        _ => tr!("effect-changes", what = what),
    };
    tr!("effect-until-end-of-turn", effect = change)
}

/// An effect in a few words, capitalized ("Untap target"); see
/// [`describe_effect`].
pub fn short(e: &Effect) -> String {
    capitalized(&describe_effect(e))
}

impl std::fmt::Display for crate::mana::Color {
    /// "white", as rules text names it.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use crate::mana::Color as C;
        f.write_str(&match self {
            C::White => tr!("color-white"),
            C::Blue => tr!("color-blue"),
            C::Black => tr!("color-black"),
            C::Red => tr!("color-red"),
            C::Green => tr!("color-green"),
        })
    }
}

impl std::fmt::Display for ManaType {
    /// "green", "colorless".
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&match self {
            ManaType::White => tr!("color-white"),
            ManaType::Blue => tr!("color-blue"),
            ManaType::Black => tr!("color-black"),
            ManaType::Red => tr!("color-red"),
            ManaType::Green => tr!("color-green"),
            ManaType::Colorless => tr!("color-colorless"),
        })
    }
}

impl std::fmt::Display for crate::turn::Step {
    /// The step or main phase as rules text names it ("upkeep step",
    /// "precombat main phase").
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use crate::turn::Step as S;
        f.write_str(&match self {
            S::Untap => tr!("step-untap"),
            S::Upkeep => tr!("step-upkeep"),
            S::Draw => tr!("step-draw"),
            S::PrecombatMain => tr!("step-precombat-main"),
            S::BeginningOfCombat => tr!("step-beginning-of-combat"),
            S::DeclareAttackers => tr!("step-declare-attackers"),
            S::DeclareBlockers => tr!("step-declare-blockers"),
            S::FirstStrikeCombatDamage => tr!("step-first-strike-combat-damage"),
            S::CombatDamage => tr!("step-combat-damage"),
            S::EndOfCombat => tr!("step-end-of-combat"),
            S::PostcombatMain => tr!("step-postcombat-main"),
            S::End => tr!("step-end"),
            S::Cleanup => tr!("step-cleanup"),
        })
    }
}

/// Rule 500.1: the phase a step is part of ("beginning phase"); a main
/// phase is its own ("precombat main phase").
pub fn phase_name(step: crate::turn::Step) -> String {
    use crate::turn::Step as S;
    match step {
        S::Untap | S::Upkeep | S::Draw => tr!("phase-beginning"),
        S::PrecombatMain => tr!("phase-precombat-main"),
        S::BeginningOfCombat
        | S::DeclareAttackers
        | S::DeclareBlockers
        | S::FirstStrikeCombatDamage
        | S::CombatDamage
        | S::EndOfCombat => tr!("phase-combat"),
        S::PostcombatMain => tr!("phase-postcombat-main"),
        S::End | S::Cleanup => tr!("phase-ending"),
    }
}

impl std::fmt::Display for crate::target::Target {
    /// The object or player chosen ("#12", "P1"), or "no target".
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use crate::target::Target as T;
        match self {
            T::Object(id) => write!(f, "{id}"),
            T::Player(p) => write!(f, "{p}"),
            T::Unchosen => f.write_str(&tr!("target-none")),
        }
    }
}

impl std::fmt::Display for crate::effect::TextWord {
    /// The word a text-changing effect replaces ("red", "Swamp", "Elf").
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use crate::effect::TextWord as W;
        match self {
            W::Color(c) => write!(f, "{c}"),
            W::BasicLandType(t) | W::CreatureType(t) => f.write_str(&i18n::subtype(t)),
        }
    }
}

/// A zone as a log line names it ("the battlefield", "Alice's graveyard").
pub fn zone_name(state: &GameState, zone: crate::zone::Zone) -> String {
    use crate::zone::Zone as Z;
    let name = |p: crate::ids::PlayerId| {
        state
            .players
            .iter()
            .find(|x| x.id == p)
            .map_or_else(|| p.to_string(), |x| crate::i18n::player_name(&x.name))
    };
    match zone {
        Z::Library(p) => tr!("zone-library", player = name(p)),
        Z::Hand(p) => tr!("zone-hand", player = name(p)),
        Z::Graveyard(p) => tr!("zone-graveyard", player = name(p)),
        Z::Battlefield => tr!("zone-battlefield"),
        Z::Stack => tr!("zone-stack"),
        Z::Exile => tr!("zone-exile"),
        Z::Command => tr!("zone-command"),
        Z::PhasedOut => tr!("zone-phased-out"),
        Z::Outside(_) => tr!("zone-outside"),
    }
}

/// Items in words, "a, b and c".
pub fn and_list(items: &[String]) -> String {
    match items.split_last() {
        Some((last, rest)) if !rest.is_empty() => tr!(
            "list-and",
            first = comma_list(rest.to_vec()),
            last = last.clone()
        ),
        Some((last, _)) => last.clone(),
        None => tr!("list-nothing"),
    }
}

/// Items in words, "a, b or c".
pub fn or_list(items: &[String]) -> String {
    match items.split_last() {
        Some((last, rest)) if !rest.is_empty() => tr!(
            "list-or",
            first = comma_list(rest.to_vec()),
            last = last.clone()
        ),
        Some((last, _)) => last.clone(),
        None => tr!("list-nothing"),
    }
}

/// The options a choice may be answered with, by their indexes ("option
/// 0, 2 or 3").
pub fn options_list(options: &[usize]) -> String {
    let n: Vec<String> = options.iter().map(|m| m.to_string()).collect();
    match n.len() {
        0 => tr!("options-none"),
        1 => tr!("options-one", option = n[0].clone()),
        _ => tr!("options-several", options = or_list(&n)),
    }
}

/// What "you may" asks (rules 603.5 / 608.2d), from the resolving
/// ability's oracle text: the clause after its one "may" ("Search your
/// library for a basic land card, reveal it, then shuffle and put that card
/// on top."), or the whole text when it says "may" more than once or not at
/// all.
pub fn optional_description(text: &str) -> String {
    i18n::card_text(&may_clause(text).unwrap_or_else(|| text.to_string()))
}

/// The clause after the one "may" in `text` (reminder text in parentheses
/// left out), up to the end of its sentence, capitalized; `None` unless
/// the text says "may" exactly once.
pub fn may_clause(text: &str) -> Option<String> {
    // Reminder text isn't the ability's instructions.
    let mut plain = String::new();
    let mut depth = 0;
    for c in text.chars() {
        match c {
            '(' => depth += 1,
            ')' if depth > 0 => depth -= 1,
            _ if depth == 0 => plain.push(c),
            _ => {}
        }
    }
    let lower = plain.to_lowercase();
    let mut found = lower.match_indices(" may ");
    let (at, _) = found.next()?;
    if found.next().is_some() {
        return None;
    }
    let rest = &plain[at + " may ".len()..];
    let rest = rest.lines().next().unwrap_or_default();
    let end = rest.find(". ").map_or(rest.len(), |i| i + 1);
    let clause = rest[..end].trim();
    let clause = if clause.ends_with('.') {
        clause.to_string()
    } else {
        format!("{clause}.")
    };
    Some(capitalized(&clause))
}

/// A pending decision in words, for a message naming it ("P0 to declare
/// attackers", "P0 to choose whether to: Draw a card").
pub fn describe_decision(d: &crate::state::Decision) -> String {
    use crate::state::{Decision as D, EffectChoice as C};
    let cards = |count: usize| tr!("effect-cards", count = count);
    let what = match d {
        D::Mulligan { .. } => tr!("decision-named-mulligan"),
        D::PutOnBottom { count, .. } => tr!("decision-named-put-on-bottom", cards = cards(*count)),
        D::DeclareAttackers { .. } => tr!("decision-named-declare-attackers"),
        D::DeclareBlockers { .. } => tr!("decision-named-declare-blockers"),
        D::AssignCombatDamage { .. } => tr!("decision-named-assign-combat-damage"),
        D::Discard { count, .. } => tr!("decision-named-discard", cards = cards(*count)),
        D::DivideBlockers { .. } => tr!("decision-named-divide-blockers"),
        D::ChooseAttackers { .. } => tr!("decision-named-choose-attackers"),
        D::LegendRule { name, .. } => tr!("decision-named-legend-rule", name = Arg::name(name)),
        D::EffectChoice { choice, .. } | D::ReplacementEffectChoice { choice, .. } => {
            match choice {
                C::Optional { text, effect } => {
                    let what = match text {
                        Some(text) => Some(optional_description(text)),
                        None => in_full(|| short(effect)),
                    };
                    what.map_or_else(
                        || tr!("decision-named-choose"),
                        |what| tr!("decision-named-choose-whether", what = what),
                    )
                }
                _ => tr!("decision-named-choose"),
            }
        }
        D::TriggerTargets {
            source_name,
            spell: Some(_),
            ..
        } => tr!(
            "decision-named-spell-targets",
            spell = Arg::name(source_name)
        ),
        D::TriggerTargets { source_name, .. } => tr!(
            "decision-named-trigger-targets",
            source = Arg::name(source_name)
        ),
        D::TriggerMode { source_name, .. } => tr!(
            "decision-named-trigger-mode",
            source = Arg::name(source_name)
        ),
        D::EnterChoice {
            kind: crate::ability::EnterChoiceKind::Number { min, max },
            ..
        } => match max {
            Some(max) => tr!("decision-named-enter-number", min = *min, max = *max),
            None => tr!("decision-named-enter-number-at-least", min = *min),
        },
        D::EnterChoice { .. } => tr!("decision-named-enter-choice"),
        D::EnterAsCopy { .. } => tr!("decision-named-enter-as-copy"),
        D::MaySkipStep { step, .. } => {
            tr!("decision-named-may-skip-step", step = step.to_string())
        }
        D::UntapStep { .. } => tr!("decision-named-untap-step"),
        D::MaySkipTurn { .. } => tr!("decision-named-may-skip-turn"),
        D::EnterChooseObject { .. } => tr!("decision-named-enter-choose-object"),
        D::EnterExiling { .. } => tr!("decision-named-enter-exiling"),
        D::EnterSacrificing { .. } => tr!("decision-named-enter-sacrificing"),
        D::EnterRevealing { .. } => tr!("decision-named-enter-revealing"),
        D::EnterOnlyIf { .. } => tr!("decision-named-enter-only-if"),
        D::ChoosePlayer { .. } => tr!("decision-named-choose-player"),
        D::ChooseEnchanted { .. } => tr!("decision-named-choose-enchanted"),
        D::Miracle { .. } => tr!("decision-named-miracle"),
        D::RevealDrawn { .. } => tr!("decision-named-reveal-drawn"),
        D::ChooseSpellMode { .. } => tr!("decision-named-choose-spell-mode"),
        D::Assist { .. } => tr!("decision-named-assist"),
        D::PayAssisted { .. } => tr!("decision-named-pay-assisted"),
        D::ChooseManaForChosenPlayer { .. } => tr!("decision-named-choose-mana-for-chosen-player"),
        D::DiceRolled { .. } => tr!("decision-named-dice-rolled"),
        D::ChooseSector { .. } => tr!("decision-named-choose-sector"),
        D::ChooseTargetOfOpponentsChoice { .. } => {
            tr!("decision-named-choose-target-of-opponents-choice")
        }
        D::OpeningHand { .. } => tr!("decision-named-opening-hand"),
        D::PreventionShieldChoice { .. } => tr!("decision-named-prevention-shield"),
        D::ShieldRecipientChoice { .. } => tr!("decision-named-shield-recipients"),
        D::OptionalReplacement { name, .. } => tr!(
            "decision-named-optional-replacement",
            card = Arg::name(name)
        ),
        D::OptionalRedirection { .. } => tr!("decision-named-optional-redirection"),
        D::OrderLibraryCards { .. } => tr!("decision-named-order-library-cards"),
        D::OrderGraveyardCards { .. } => tr!("decision-named-order-graveyard-cards"),
        D::PreventionDivisionChoice { .. } => tr!("decision-named-prevention-division"),
        D::OptionalPreventionChoice { .. } => tr!("decision-named-optional-prevention"),
    };
    tr!(
        "decision-named",
        player = d.player().to_string(),
        what = what
    )
}
