use crate::helpers::*;
use crate::ids::THE_MEEP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// The Meep: Ward—Pay 3 life.
// Whenever The Meep attacks, you may sacrifice another creature. If you do, creatures you control have base power and toughness X/X until end of turn, where X is the sacrificed creature's mana value.
pub fn card() -> CardDefinition {
    let sacrificed = || Amount::Quantity {
        of: Objects::named("paid"),
        what: Quantity::ManaValue,
    };
    CardDefinition::creature(THE_MEEP, "The Meep", "{2}{B}", &["Alien"], 0, 4)
        .legendary()
        .with_ability(Ability::ward("", 3))
        .with_ability(
            Ability::when_attacks(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: creatures_you_control().other(),
                },
                // Rule 611.2c: the creatures you control as it resolves; the
                // sacrificed one's mana value as it last existed (608.2h).
                then: Some(Box::new(Effect::set_base_power_toughness(
                    Objects::Matching(creatures_you_control()),
                    sacrificed(),
                    sacrificed(),
                    true,
                ))),
                otherwise: None,
            })
            .with_text("Whenever The Meep attacks, you may sacrifice another creature. If you do, creatures you control have base power and toughness X/X until end of turn, where X is the sacrificed creature's mana value."),
        )
}
