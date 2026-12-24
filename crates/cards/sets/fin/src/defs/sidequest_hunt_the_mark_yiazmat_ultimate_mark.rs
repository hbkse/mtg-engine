use crate::helpers::*;
use crate::ids::SIDEQUEST_HUNT_THE_MARK_YIAZMAT_ULTIMATE_MARK;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sidequest: Hunt the Mark: When this enchantment enters, destroy up to one target creature.
// At the beginning of your end step, if a creature died under an opponent's control this turn, create a Treasure token. Then if you control three or more Treasures, transform this enchantment.
// // Yiazmat, Ultimate Mark: {1}{B}, Sacrifice another creature or artifact: Yiazmat gains indestructible until end of turn. Tap it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        SIDEQUEST_HUNT_THE_MARK_YIAZMAT_ULTIMATE_MARK,
        "Sidequest: Hunt the Mark",
        "{3}{B}{B}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().optional()],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this enchantment enters, destroy up to one target creature."),
    )
    .with_ability(
        // Rule 603.10a: the creature is judged as it last existed.
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::happened_this_turn(EventFilter::dies(
                ObjectFilter::creature().opponent_controls(),
            )),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("fin", token_ids::TREASURE), 1),
                Effect::when(
                    control_at_least(ObjectFilter::permanent().subtype("Treasure"), 3),
                    Effect::Transform(Objects::This),
                ),
            ]),
        )
        .with_text("At the beginning of your end step, if a creature died under an opponent's control this turn, create a Treasure token. Then if you control three or more Treasures, transform this enchantment."),
    )
    .with_back_face(
        CardDefinition::creature(
            SIDEQUEST_HUNT_THE_MARK_YIAZMAT_ULTIMATE_MARK,
            "Yiazmat, Ultimate Mark",
            "",
            &["Dragon"],
            5,
            6,
        )
        .legendary()
        .with_color_indicator(&[Color::Black])
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}"), Cost::SacrificeMatching(artifact_or_creature().other())],
                vec![],
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::This, Keyword::Indestructible),
                    Effect::Tap(Objects::This),
                ]),
            )
            .with_text("{1}{B}, Sacrifice another creature or artifact: Yiazmat gains indestructible until end of turn. Tap it."),
        ),
    )
}
