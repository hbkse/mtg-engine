use crate::helpers::*;
use crate::ids::AGATHA_OF_THE_VILE_CAULDRON;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};

// Agatha of the Vile Cauldron: Activated abilities of creatures you control cost {X} less to activate, where X is Agatha's power. This effect can't reduce the mana in that cost to less than one mana.
// {4}{R}{G}: Other creatures you control get +1/+1 and gain trample and haste until end of turn.
pub fn card() -> CardDefinition {
    let others = || Objects::Matching(creatures_you_control().other());
    CardDefinition::creature(
        AGATHA_OF_THE_VILE_CAULDRON,
        "Agatha of the Vile Cauldron",
        "{R}{G}",
        &["Human", "Warlock"],
        1,
        1,
    )
    .legendary()
    // Rules 602.2b / 601.2f / 118.7a: never below one mana.
    .with_ability(Ability::Static(
        StaticAbility::activation_cost_reduction(
            creatures_you_control(),
            Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            },
        )
        .leaving_at_least(1),
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{4}{R}{G}")],
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: others(),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                },
                Effect::gain_keyword(others(), Trample),
                Effect::gain_keyword(others(), Haste),
            ]),
        )
        .with_text("{4}{R}{G}: Other creatures you control get +1/+1 and gain trample and haste until end of turn."),
    )
}
