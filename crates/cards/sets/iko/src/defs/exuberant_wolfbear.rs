use crate::ids::EXUBERANT_WOLFBEAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Exuberant Wolfbear: Whenever this creature attacks, you may have the base power and toughness of target Human you control become equal to this creature's power and toughness until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EXUBERANT_WOLFBEAR, "Exuberant Wolfbear", "{3}{G}", &["Wolf", "Bear"], 4, 4)
    .with_ability(Ability::triggered(
        Trigger::this_attacks(),
        vec![TargetSpec::object(ObjectFilter::permanent().you_control().subtype("Human"))],
        Effect::Optional {
            effect: Box::new(Effect::set_base_power_toughness(
                Objects::Target(0),
                Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
                Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Toughness,
                },
                true,
            )),
        },
    )
    .with_text("Whenever this creature attacks, you may have the base power and toughness of target Human you control become equal to this creature's power and toughness until end of turn."))
}
