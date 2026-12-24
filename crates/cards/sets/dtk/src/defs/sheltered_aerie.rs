use crate::helpers::*;
use crate::ids::SHELTERED_AERIE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sheltered Aerie: Enchant land
// Enchanted land has "{T}: Add two mana of any one color."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SHELTERED_AERIE,
        "Sheltered Aerie",
        "{2}{G}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: all_colors().to_vec(),
                count: 2,
            }),
        )),
    }))
}
