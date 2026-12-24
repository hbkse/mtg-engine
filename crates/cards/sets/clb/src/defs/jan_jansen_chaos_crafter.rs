use crate::helpers::*;
use crate::ids::JAN_JANSEN_CHAOS_CRAFTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Jan Jansen, Chaos Crafter: Haste
// {T}, Sacrifice an artifact creature: Create two Treasure tokens.
// {T}, Sacrifice a noncreature artifact: Create two 1/1 colorless Construct artifact creature tokens.
pub fn card() -> CardDefinition {
    let artifact = || {
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control()
    };
    CardDefinition::creature(JAN_JANSEN_CHAOS_CRAFTER, "Jan Jansen, Chaos Crafter", "{R}{W}{B}", &["Gnome", "Artificer"], 3, 3)
        .legendary()
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::SacrificeMatching(
                        artifact().with(Predicate::Type(vec![CardType::Creature])),
                    ),
                ],
                vec![],
                Effect::create_tokens(token("clb", token_ids::TREASURE), 2),
            )
            .with_text("{T}, Sacrifice an artifact creature: Create two Treasure tokens."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::SacrificeMatching(artifact().not_type(CardType::Creature)),
                ],
                vec![],
                Effect::create_tokens(token("clb", token_ids::CONSTRUCT_1_1_COLORLESS_ARTIFACT), 2),
            )
            .with_text("{T}, Sacrifice a noncreature artifact: Create two 1/1 colorless Construct artifact creature tokens."),
        )
}
