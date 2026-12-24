use crate::ids::SLEDGE_CLASS_SEEDSHIP;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Sledge-Class Seedship: Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 7+.)
// 7+ | Flying
// Whenever this Spacecraft attacks, you may put a creature card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SLEDGE_CLASS_SEEDSHIP, "Sledge-Class Seedship", "{2}{G}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(4, 5)
        .with_ability(Ability::station())
        .station_symbol(
            7,
            vec![
                Ability::Keyword(Keyword::Flying),
                // The attack trigger is printed in the 7+ striation (rule 722.2).
                Ability::triggered(
                    Trigger::this_attacks(),
                    vec![],
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::Controller),
                        filter: ObjectFilter::card_in_hand().with_type(Creature),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                )
                .with_text("Whenever this Spacecraft attacks, you may put a creature card from your hand onto the battlefield."),
            ],
            true,
        )
}
