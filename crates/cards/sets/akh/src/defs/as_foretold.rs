use crate::helpers::*;
use crate::ids::AS_FORETOLD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// As Foretold: At the beginning of your upkeep, put a time counter on this enchantment.
// Once each turn, you may pay {0} rather than pay the mana cost for a spell you cast with mana value X or less, where X is the number of time counters on this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AS_FORETOLD, "As Foretold", "{2}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::You),
                vec![],
                put_counters(Objects::This, named("time"), 1),
            )
            .with_text("At the beginning of your upkeep, put a time counter on this enchantment."),
        )
        .with_ability(Ability::Static(StaticAbility::SpellAlternativeCost {
            spells: ObjectFilter::in_zone(FilterZone::Any).max_mana_value_amount(
                Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(named("time")),
                },
            ),
            cost: cost("{0}"),
            once_each_turn: true,
            casters: mtg_engine_core::ability::Who::You,
            x_is: None,
            other: vec![],
            as_though_flash: false,
        }))
}
