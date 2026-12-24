use crate::helpers::*;
use crate::ids::BILBO_UNEXPECTED_ADVENTURER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Bilbo, Unexpected Adventurer: Bilbo can't be blocked by creatures with power 3 or greater.
// Whenever Bilbo deals combat damage to a player or battle, put up to one target nonland permanent card with mana value 3 or less from a graveyard onto the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BILBO_UNEXPECTED_ADVENTURER,
        "Bilbo, Unexpected Adventurer",
        "{3}{W}",
        &["Halfling", "Rogue"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().min_power(3)),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::deals_combat_damage_to_player_or_battle(ObjectFilter::attached_self()),
            vec![
                TargetSpec::object(
                    permanent_card(FilterZone::Graveyard)
                        .not_type(CardType::Land)
                        .max_mana_value(3),
                )
                .optional(),
            ],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: true,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        )
        .with_text("Whenever Bilbo deals combat damage to a player or battle, put up to one target nonland permanent card with mana value 3 or less from a graveyard onto the battlefield under its owner's control."),
    )
}
