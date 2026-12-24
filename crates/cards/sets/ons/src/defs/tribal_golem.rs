use crate::helpers::*;
use crate::ids::TRIBAL_GOLEM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tribal Golem: This creature has trample as long as you control a Beast, haste as long as you control a Goblin, first strike as long as you control a Soldier, flying as long as you control a Wizard, and "{B}: Regenerate this creature" as long as you control a Zombie.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRIBAL_GOLEM, "Tribal Golem", "{6}", &["Golem"], 4, 4)
        .also_type(CardType::Artifact)
        .with_ability(as_long_as_you_control(
            "Beast",
            Ability::Keyword(Keyword::Trample),
        ))
        .with_ability(as_long_as_you_control(
            "Goblin",
            Ability::Keyword(Keyword::Haste),
        ))
        .with_ability(as_long_as_you_control(
            "Soldier",
            Ability::Keyword(Keyword::FirstStrike),
        ))
        .with_ability(as_long_as_you_control(
            "Wizard",
            Ability::Keyword(Keyword::Flying),
        ))
        .with_ability(as_long_as_you_control(
            "Zombie",
            Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
                .with_text("{B}: Regenerate this creature."),
        ))
}

fn as_long_as_you_control(subtype: &str, ability: Ability) -> Ability {
    self_static(
        you_control_one(of_type(subtype)),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(ability),
        },
    )
}
