use crate::helpers::*;
use crate::ids::REGAL_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Regal Sliver: Sliver creatures you control have "When this creature enters, Slivers you control get +1/+1 until end of turn if you're the monarch. Otherwise, you become the monarch."
pub fn card() -> CardDefinition {
    CardDefinition::creature(REGAL_SLIVER, "Regal Sliver", "{3}{W}", &["Sliver"], 3, 3)
        .with_ability(have(
            creatures_you_control().subtype("Sliver"),
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::if_else(
                    Condition::you_are_the_monarch(),
                    Effect::Pump {
                        what: Objects::Matching(ObjectFilter::permanent().you_control().subtype("Sliver")),
                        power: Amount::Fixed(1),
                        toughness: Amount::Fixed(1),
                    },
                    Effect::become_monarch(PlayerRef::Controller),
                ),
            )
            .with_text("When this creature enters, Slivers you control get +1/+1 until end of turn if you're the monarch. Otherwise, you become the monarch."),
        ))
}
