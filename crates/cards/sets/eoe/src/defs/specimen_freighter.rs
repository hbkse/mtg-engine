use crate::ids::SPECIMEN_FREIGHTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Specimen Freighter: When this Spacecraft enters, return up to two target non-Spacecraft creatures to their owners' hands.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 9+.)
// 9+ | Flying
// Whenever this Spacecraft attacks, defending player mills four cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SPECIMEN_FREIGHTER, "Specimen Freighter", "{5}{U}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(4, 7)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::creature().not_subtype("Spacecraft"),
                )
                .up_to(Amount::Fixed(2))],
                Effect::ReturnToHand(Objects::EachTarget),
            )
            .with_text("When this Spacecraft enters, return up to two target non-Spacecraft creatures to their owners' hands."),
        )
        .with_ability(Ability::station())
        .station_symbol(
            9,
            vec![
                Ability::Keyword(Keyword::Flying),
                Ability::triggered(
                    Trigger::this_attacks(),
                    vec![],
                    Effect::Mill {
                        player: PlayerRef::DefendingPlayer,
                        count: Amount::Fixed(4),
                    },
                )
                .with_text("Whenever this Spacecraft attacks, defending player mills four cards."),
            ],
            true,
        )
}
