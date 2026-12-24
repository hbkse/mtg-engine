use crate::helpers::*;
use crate::ids::CASCADING_CATARACTS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Cascading Cataracts: Indestructible
// {T}: Add {C}.
// {5}, {T}: Add five mana in any combination of colors.
pub fn card() -> CardDefinition {
    CardDefinition::land(CASCADING_CATARACTS, "Cascading Cataracts")
        .with_keywords(&[Keyword::Indestructible])
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(Ability::mana_ability(
            vec![mana("{5}"), Cost::Tap],
            Effect::produce(ManaProduce::AnyCombination {
                count: Amount::Fixed(5),
                options: all_colors(),
                colors_of: None,
            }),
        ))
}
