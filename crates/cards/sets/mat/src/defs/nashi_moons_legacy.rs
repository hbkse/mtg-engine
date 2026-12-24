use crate::ids::NASHI_MOONS_LEGACY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nashi, Moon's Legacy: Menace, ward {1}
// Whenever Nashi attacks, exile up to one target legendary or Rat card from your graveyard and copy it. You may cast the copy. (You still pay its costs. A copy of a permanent spell becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NASHI_MOONS_LEGACY,
        "Nashi, Moon's Legacy",
        "{B}{G}{U}",
        &["Rat", "Shaman"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::ward("{1}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_own().any_of(vec![
                    ObjectFilter::card_in_graveyard().supertype(Supertype::Legendary),
                    ObjectFilter::card_in_graveyard().subtype("Rat"),
                ]),
            )
            .optional()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // Rules 707.12 / 608.2g: copy it, then may cast the copy
                // (paying its costs).
                Effect::cast_copy_of(Objects::named("exiled"), false),
            ]),
        )
        .with_text("Whenever Nashi attacks, exile up to one target legendary or Rat card from your graveyard and copy it. You may cast the copy. (You still pay its costs. A copy of a permanent spell becomes a token.)"),
    )
}
