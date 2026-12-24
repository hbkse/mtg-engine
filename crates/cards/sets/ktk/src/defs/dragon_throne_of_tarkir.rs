use crate::helpers::*;
use crate::ids::DRAGON_THRONE_OF_TARKIR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dragon Throne of Tarkir: Equipped creature has defender and "{2}, {T}: Other creatures you control gain trample and get +X/+X until end of turn, where X is this creature's power."
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(DRAGON_THRONE_OF_TARKIR, "Dragon Throne of Tarkir", "{4}", "{3}")
        .legendary()
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Defender))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(
                    vec![mana("{2}"), Cost::Tap],
                    vec![],
                    Effect::seq(vec![
                        Effect::call("remembered", Objects::Matching(creatures_you_control().other())),
                        Effect::gain_keyword(Objects::named("remembered"), Keyword::Trample),
                        Effect::Pump {
                            what: Objects::named("remembered"),
                            power: Amount::Quantity { of: Objects::This, what: Quantity::Power },
                            toughness: Amount::Quantity { of: Objects::This, what: Quantity::Power },
                        },
                    ]),
                )
                .with_text("{2}, {T}: Other creatures you control gain trample and get +X/+X until end of turn, where X is this creature's power."),
            ),
        }))
}
