use crate::helpers::*;
use crate::ids::COLOSSAL_BADGER_DIG_DEEP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Colossal Badger: When this creature enters, you gain 3 life.
// // Dig Deep: Choose target creature. Mill four cards, then put a +1/+1 counter on that creature for each creature card milled this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COLOSSAL_BADGER_DIG_DEEP,
        "Colossal Badger",
        "{5}{G}",
        &["Badger"],
        6,
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(3))
            .with_text("When this creature enters, you gain 3 life."),
    )
    .with_adventure(
        CardDefinition::sorcery(COLOSSAL_BADGER_DIG_DEEP, "Dig Deep", "{1}{G}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(4),
                    }
                    .named("milled"),
                    Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: CounterKind::PlusOnePlusOne,
                        count: count(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .with_type(CardType::Creature)
                                .among(Objects::named("milled")),
                        ),
                    },
                ]),
            ),
    )
}
