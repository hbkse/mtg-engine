use crate::ids::CURSE_OF_MISFORTUNES;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate};

// Curse of Misfortunes: Enchant player
// At the beginning of your upkeep, you may search your library for a Curse card that doesn't have the same name as a Curse attached to enchanted player, put it onto the battlefield attached to that player, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        CURSE_OF_MISFORTUNES,
        "Curse of Misfortunes",
        "{4}{B}",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::Search {
                        shuffle: true,
                        filter: ObjectFilter::card_in_library().subtype("Curse").with(
                            Predicate::DifferentNameFrom(Box::new(
                                ObjectFilter::permanent()
                                    .subtype("Curse")
                                    .with(Predicate::AttachedToPlayer(
                                        ControllerFilter::EnchantedPlayer,
                                    )),
                            )),
                        ),
                        max: Amount::Fixed(1),
                        together: vec![],
                        destination: CardDestination::Stay,
                    }.named("found"),
                    Effect::put_onto_battlefield_attached_to_player(
                        Objects::named("found"),
                        PlayerRef::EnchantedPlayer,
                    ),
                ])),
            },
        )
        .with_text("At the beginning of your upkeep, you may search your library for a Curse card that doesn't have the same name as a Curse attached to enchanted player, put it onto the battlefield attached to that player, then shuffle."),
    )
}
