use crate::helpers::*;
use crate::ids::BEREAVED_SURVIVOR_DAUNTLESS_AVENGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Bereaved Survivor: When another creature you control dies, transform this creature.
// // Dauntless Avenger: Whenever this creature attacks, return target creature card with mana value 2 or less from your graveyard to the battlefield tapped and attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEREAVED_SURVIVOR_DAUNTLESS_AVENGER,
        "Bereaved Survivor",
        "{2}{W}",
        &["Human", "Peasant"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().other()),
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("When another creature you control dies, transform this creature."),
    )
    .with_back_face(
        CardDefinition::creature(
            BEREAVED_SURVIVOR_DAUNTLESS_AVENGER,
            "Dauntless Avenger",
            "",
            &["Human", "Soldier"],
            3,
            2,
        )
        .with_color_indicator(&[Color::White])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    creature_card_in_your_graveyard().max_mana_value(2),
                )],
                Effect::seq(vec![
                    Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: true,
                        counters: vec![],
                    }.named("entered"),
                    // Rule 508.4: tapped and attacking.
                    Effect::PutIntoCombatAttacking(Objects::named("entered")),
                ]),
            )
            .with_text("Whenever this creature attacks, return target creature card with mana value 2 or less from your graveyard to the battlefield tapped and attacking."),
        ),
    )
}
