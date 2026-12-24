use crate::ids::HIBERNATIONS_END;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::*;

// Hibernation's End: Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// Whenever you pay this enchantment's cumulative upkeep, you may search your library for a creature card with mana value equal to the number of age counters on this enchantment, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HIBERNATIONS_END, "Hibernation's End", "{4}{G}")
        .with_ability(Ability::cumulative_upkeep("{1}"))
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::CumulativeUpkeepPaid)
                        .object(ObjectFilter::attached_self()),
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::Search {
                        shuffle: true,
                        filter: ObjectFilter::card_in_library()
                            .with_type(CardType::Creature)
                            .mana_value_amount(Amount::age_counters()),
                        max: Amount::Fixed(1),
                        together: vec![],
                        destination: CardDestination::Battlefield,
                    }),
                },
            )
            .with_text("Whenever you pay this enchantment's cumulative upkeep, you may search your library for a creature card with mana value equal to the number of age counters on this enchantment, put it onto the battlefield, then shuffle."),
        )
}
