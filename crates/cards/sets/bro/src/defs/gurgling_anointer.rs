use crate::helpers::*;
use crate::ids::GURGLING_ANOINTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gurgling Anointer: Flying
// Whenever you draw your second card each turn, put a +1/+1 counter on this creature.
// When this creature dies, return another target creature card with mana value less than or equal to this creature's power from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GURGLING_ANOINTER,
        "Gurgling Anointer",
        "{2}{B}",
        &["Phyrexian", "Horror"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("Whenever you draw your second card each turn, put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Creature)
                    .max_mana_value_amount(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    })
                    .other(),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        )
        .with_text("When this creature dies, return another target creature card with mana value less than or equal to this creature's power from your graveyard to the battlefield."),
    )
}
