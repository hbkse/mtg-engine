use crate::ids::ALL_SUNS_DAWN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// All Suns' Dawn: For each color, return up to one target card of that color from your graveyard to your hand. Exile All Suns' Dawn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ALL_SUNS_DAWN, "All Suns' Dawn", "{4}{G}").spell(
        Color::ALL
            .into_iter()
            .map(|color| {
                TargetSpec::object(ObjectFilter::card_in_graveyard().color(color).you_own())
                    .optional()
                    .separate_word()
            })
            .collect(),
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::EachTarget),
            Effect::exile(Objects::This),
        ]),
    )
}
