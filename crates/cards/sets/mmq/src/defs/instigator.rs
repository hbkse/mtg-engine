use crate::helpers::*;
use crate::ids::INSTIGATOR;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Instigator: {1}{B}{B}, {T}, Discard a card: Creatures target player controls attack this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INSTIGATOR,
        "Instigator",
        "{1}{B}",
        &["Human", "Spellshaper"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}{B}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::player()],
            // Rules 508.1d / 611.2c: a rule for the turn, so it also
            // covers creatures that player gets later.
            Effect::player_gets(
                PlayerRef::Target(0),
                StaticAbility::Restriction {
                    filter: ObjectFilter::creature().you_control(),
                    restriction: Restriction::attacks_this_turn_if_able(),
                },
            ),
        )
        .with_text("{1}{B}{B}, {T}, Discard a card: Creatures target player controls attack this turn if able."),
    )
}
