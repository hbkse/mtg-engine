use crate::ids::WAY_OF_THE_PYROMANCER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Way of the Pyromancer: When Way of the Pyromancer enters, empower Jace 2. Planeswalkers you control have "[+1]: Add {R}."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WAY_OF_THE_PYROMANCER, "Way of the Pyromancer", "{1}{R}")
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::empower_jace(2))
                .with_text("When Way of the Pyromancer enters, empower Jace 2."),
        )
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Planeswalker)
                .you_control(),
            ability: Box::new(
                Ability::loyalty(1, vec![], Effect::add_mana(ManaType::Red))
                    .with_text("[+1]: Add {R}."),
            ),
        }))
}
