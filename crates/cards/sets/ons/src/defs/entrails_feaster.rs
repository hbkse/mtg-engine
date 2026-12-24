use crate::helpers::*;
use crate::ids::ENTRAILS_FEASTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Entrails Feaster: At the beginning of your upkeep, you may exile a creature card from a graveyard. If you do, put a +1/+1 counter on this creature. If you don't, tap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENTRAILS_FEASTER,
        "Entrails Feaster",
        "{B}",
        &["Zombie", "Cat"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }
                .named("chosen"),
                Effect::exile(Objects::named("chosen")).named("exiled"),
                Effect::if_else(
                    Condition::AmountAtLeast {
                        amount: Amount::named("exiled"),
                        n: 1,
                    },
                    Effect::plus_one_counters_on_self(1),
                    Effect::Tap(Objects::This),
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, you may exile a creature card from a graveyard. If you do, put a +1/+1 counter on this creature. If you don't, tap this creature."),
    )
}
