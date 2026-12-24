use crate::ids::MIZZIXS_MASTERY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mizzix's Mastery: Exile target card that's an instant or sorcery from your graveyard. For each card exiled this way, copy it, and you may cast the copy without paying its mana cost. Exile Mizzix's Mastery.
// Overload {5}{R}{R}{R} (You may cast this spell for its overload cost. If you do, change "target" in its text to "each.")
pub fn card() -> CardDefinition {
    // Rule 707.12: the copies are made and cast as this resolves, in the
    // order you choose.
    let exile_and_copy = |what: Objects| {
        Effect::seq(vec![
            Effect::exile(what).named("exiled"),
            Effect::cast_copies_free(Objects::named("exiled"), u32::MAX),
            Effect::exile(Objects::This),
        ])
    };
    let card = || {
        ObjectFilter::card_in_graveyard()
            .you_own()
            .any_type(&[CardType::Instant, CardType::Sorcery])
    };
    CardDefinition::sorcery(MIZZIXS_MASTERY, "Mizzix's Mastery", "{3}{R}")
        .spell(
            vec![TargetSpec::object(card())],
            exile_and_copy(Objects::Target(0)),
        )
        .with_overload("{5}{R}{R}{R}", exile_and_copy(Objects::Matching(card())))
}
