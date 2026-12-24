use crate::helpers::*;
use crate::ids::DIVERGENT_GROWTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Divergent Growth: Until end of turn, lands you control gain "{T}: Add one mana of any color."
pub fn card() -> CardDefinition {
    CardDefinition::instant(DIVERGENT_GROWTH, "Divergent Growth", "{G}").spell(
        vec![],
        Effect::gain_ability(
            Objects::Matching(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            ),
            Ability::tap_for_mana_of_choice(&all_colors()),
        ),
    )
}
