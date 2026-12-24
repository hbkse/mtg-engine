use crate::tokens::mana_ability;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::ObjectFilter;

/// Settlement: a green Aura enchantment token with enchant land and
/// "Enchanted land has '{T}: Add one mana of any color.'"
pub fn token() -> CardDefinition {
    let mut token = CardDefinition::artifact_token("Settlement", &["Aura"]);
    token.types = vec![CardType::Enchantment];
    token.colors = vec![Color::Green];
    token
        .with_ability(Ability::enchant(
            ObjectFilter::permanent().with_type(CardType::Land),
        ))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(mana_ability(
                vec![Cost::Tap],
                ManaProduce::Choice {
                    options: ManaType::ALL[..5].to_vec(),
                    count: 1,
                },
            )),
        }))
}
