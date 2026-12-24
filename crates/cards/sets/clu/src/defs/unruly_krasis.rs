use crate::helpers::*;
use crate::ids::UNRULY_KRASIS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Unruly Krasis: Trample
// Whenever this creature attacks, you may have the base power and toughness of another target creature you control become X/X until end of turn, where X is this creature's power.
// {3}{G}{U}: Adapt 3. (If this creature has no +1/+1 counters on it, put three +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    let its_power = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Power,
    };
    CardDefinition::creature(UNRULY_KRASIS, "Unruly Krasis", "{1}{G}{U}", &["Shark", "Octopus", "Lizard"], 4, 4)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(creatures_you_control().other())],
                Effect::Optional {
                    effect: Box::new(Effect::set_base_power_toughness(
                        Objects::Target(0),
                        its_power(),
                        its_power(),
                        true,
                    )),
                },
            )
            .with_text("Whenever this creature attacks, you may have the base power and toughness of another target creature you control become X/X until end of turn, where X is this creature's power."),
        )
        .with_ability(
            Ability::activated(vec![mana("{3}{G}{U}")], vec![], Effect::adapt(3))
                .with_text("{3}{G}{U}: Adapt 3. (If this creature has no +1/+1 counters on it, put three +1/+1 counters on it.)"),
        )
}
