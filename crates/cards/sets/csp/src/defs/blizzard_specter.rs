use crate::helpers::*;
use crate::ids::BLIZZARD_SPECTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Blizzard Specter: Flying
// Whenever this creature deals combat damage to a player, choose one —
// • That player returns a permanent they control to its owner's hand.
// • That player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLIZZARD_SPECTER,
        "Blizzard Specter",
        "{2}{U}{B}",
        &["Specter"],
        2,
        3,
    )
    .with_supertype(Supertype::Snow)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_deals_combat_damage_to_player(),
            None,
            vec![
                (
                    vec![],
                    Effect::seq(vec![
                        Effect::choose_objects(
                            PlayerRef::Triggering,
                            ObjectFilter::permanent()
                                .controlled_by(ControllerFilter::TriggeringPlayer),
                            1,
                        ).named("chosen"),
                        Effect::ReturnToHand(Objects::named("chosen")),
                    ]),
                ),
                (vec![], discard_for(1, PlayerRef::Triggering)),
            ],
            false,
        )
        .with_text("Whenever this creature deals combat damage to a player, choose one —\n• That player returns a permanent they control to its owner's hand.\n• That player discards a card."),
    )
}
