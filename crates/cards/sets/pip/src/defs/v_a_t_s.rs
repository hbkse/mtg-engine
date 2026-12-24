use crate::ids::V_A_T_S;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{TargetSpec, Together};

// V.A.T.S.: Split second (As long as this spell is on the stack, players can't cast spells or activate abilities that aren't mana abilities.)
// Choose any number of target creatures with equal toughness. Destroy the chosen creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(V_A_T_S, "V.A.T.S.", "{2}{B}{B}")
        .with_keywords(&[Keyword::SplitSecond])
        .spell(
            vec![
                TargetSpec::creature()
                    .any_number()
                    .together(Together::EqualToughness),
            ],
            Effect::Destroy(Objects::EachTarget),
        )
}
