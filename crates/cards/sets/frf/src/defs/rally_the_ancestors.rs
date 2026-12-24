use crate::ids::RALLY_THE_ANCESTORS;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Rally the Ancestors: Return each creature card with mana value X or less from your graveyard to the battlefield. Exile those creatures at the beginning of your next upkeep. Exile Rally the Ancestors.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RALLY_THE_ANCESTORS, "Rally the Ancestors", "{X}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::Matching(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Creature)
                        .max_mana_value_amount(Amount::X),
                ),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            }
            .named("entered"),
            // Rule 603.7c: those creatures, fixed as the trigger is created.
            Effect::Delayed {
                at: DelayedAt::NextTime(Box::new(Trigger::your_upkeep())),
                effect: Box::new(Effect::exile(Objects::named("entered"))),
                targets: vec![],
                this_turn: false,
            },
            Effect::exile(Objects::This),
        ]),
    )
}
