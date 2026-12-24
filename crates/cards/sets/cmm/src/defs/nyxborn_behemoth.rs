use crate::helpers::*;
use crate::ids::NYXBORN_BEHEMOTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nyxborn Behemoth: This spell costs {X} less to cast, where X is the total mana value of noncreature enchantments you control.
// Trample
// {1}{G}, Sacrifice another enchantment: This creature gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    let enchantments = || {
        ObjectFilter::permanent()
            .with_type(CardType::Enchantment)
            .you_control()
    };
    CardDefinition::creature(NYXBORN_BEHEMOTH, "Nyxborn Behemoth", "{10}{G}{G}", &["Beast"], 10, 10)
        .also_type(CardType::Enchantment)
        .with_ability(Ability::CostsLessBy(Amount::Aggregate {
            over: Objects::Matching(enchantments().except(ObjectFilter::creature())),
            what: Aggregate::TotalManaValue,
        }))
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}{G}"),
                    Cost::SacrificeMatching(enchantments().other()),
                ],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Indestructible),
            )
            .with_text("{1}{G}, Sacrifice another enchantment: This creature gains indestructible until end of turn."),
        )
}
