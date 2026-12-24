use crate::helpers::*;
use crate::ids::LOTUS_VALE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lotus Vale: If this land would enter, sacrifice two untapped lands instead. If you do, put this land onto the battlefield. If you don't, put it into its owner's graveyard.
// {T}: Add three mana of any one color.
pub fn card() -> CardDefinition {
    CardDefinition::land(LOTUS_VALE, "Lotus Vale")
        .with_ability(Ability::enters_only_if_you_sacrifice(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .tapped(false),
            2,
        ))
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 3,
            }),
        ))
}
