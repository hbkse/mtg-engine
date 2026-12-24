use crate::helpers::*;
use crate::ids::ANAX_HARDENED_IN_THE_FORGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Anax, Hardened in the Forge: Anax's power is equal to your devotion to red. (Each {R} in the mana costs of permanents you control counts toward your devotion to red.)
// Whenever Anax or another nontoken creature you control dies, create a 1/1 red Satyr creature token with "This token can't block." If the creature had power 4 or greater, create two of those tokens instead.
pub fn card() -> CardDefinition {
    let satyr = || token("thb", token_ids::SATYR_1_1_RED);
    CardDefinition::creature(
        ANAX_HARDENED_IN_THE_FORGE,
        "Anax, Hardened in the Forge",
        "{1}{R}{R}",
        &["Demigod"],
        0,
        3,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .star_pt(true, false)
    .with_ability(Ability::Static(StaticAbility::CharacteristicPowerToughness {
        power: Amount::Devotion(vec![Color::Red]),
        toughness: Amount::Fixed(3),
    }))
    .with_ability(
        // The dying creature is judged as it last existed (rule 603.10a).
        Ability::triggered(
            Trigger::dies(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                creatures_you_control().other().token(false),
            ])),
            vec![],
            Effect::if_else(
                Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::Power,
                    },
                    n: 4,
                },
                Effect::create_tokens(satyr(), 2),
                Effect::create_tokens(satyr(), 1),
            ),
        )
        .with_text("Whenever Anax or another nontoken creature you control dies, create a 1/1 red Satyr creature token with \"This token can't block.\" If the creature had power 4 or greater, create two of those tokens instead."),
    )
}
