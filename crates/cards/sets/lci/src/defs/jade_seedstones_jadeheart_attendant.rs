use crate::helpers::*;
use crate::ids::JADE_SEEDSTONES_JADEHEART_ATTENDANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jade Seedstones: When this artifact enters, distribute three +1/+1 counters among one, two, or three target creatures you control.
// Craft with creature {5}{G}{G} ({5}{G}{G}, Exile this artifact, Exile a creature you control or a creature card from your graveyard: Return this card transformed under its owner's control. Craft only as a sorcery.)
// // Jadeheart Attendant: When this creature enters, you gain life equal to the mana value of the exiled card used to craft it.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JADE_SEEDSTONES_JADEHEART_ATTENDANT, "Jade Seedstones", "{3}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control().divided_among_at_most(3, 3)],
                Effect::PutCounters {
                    on: Objects::EachTarget,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Listings,
                },
            )
            .with_text("When this artifact enters, distribute three +1/+1 counters among one, two, or three target creatures you control."),
        )
        .with_ability(craft_with("creature", CardType::Creature, "{5}{G}{G}"))
        .with_back_face(
            CardDefinition::creature(
                JADE_SEEDSTONES_JADEHEART_ATTENDANT,
                "Jadeheart Attendant",
                "",
                &["Golem"],
                7,
                7,
            )
            .also_type(CardType::Artifact)
            .with_color_indicator(&[Color::Green])
            // Rule 702.167c.
            .with_ability(
                Ability::when_enters(Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Aggregate {
                        over: Objects::Matching(ObjectFilter::used_to_craft_it()),
                        what: Aggregate::TotalManaValue,
                    },
                })
                .with_text("When this creature enters, you gain life equal to the mana value of the exiled card used to craft it."),
            ),
        )
}
