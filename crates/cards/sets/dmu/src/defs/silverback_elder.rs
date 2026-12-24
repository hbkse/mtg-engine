use crate::helpers::*;
use crate::ids::SILVERBACK_ELDER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Silverback Elder: Whenever you cast a creature spell, choose one —
// • Destroy target artifact or enchantment.
// • Look at the top five cards of your library. You may put a land card from among them onto the battlefield tapped. Put the rest on the bottom of your library in a random order.
// • You gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILVERBACK_ELDER,
        "Silverback Elder",
        "{2}{G}{G}{G}",
        &["Ape", "Shaman"],
        5,
        7,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::casts(Who::You, ObjectFilter::spell().with_type(CardType::Creature)),
            None,
            vec![
                (
                    vec![TargetSpec::object(artifact_or_enchantment())],
                    Effect::Destroy(Objects::Target(0)),
                ),
                (
                    vec![],
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::TopOfLibrary(5),
                        filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                        min: 0,
                        max: 1,
                        destination: CardDestination::BattlefieldTapped,
                        rest: RestDestination::BottomOfLibraryRandomOrder,
                        together: vec![],
                    },
                ),
                (vec![], Effect::gain_life(4)),
            ],
            false,
        )
        .with_text("Whenever you cast a creature spell, choose one —\n• Destroy target artifact or enchantment.\n• Look at the top five cards of your library. You may put a land card from among them onto the battlefield tapped. Put the rest on the bottom of your library in a random order.\n• You gain 4 life."),
    )
}
