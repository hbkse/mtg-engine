use crate::helpers::*;
use crate::ids::ANCIENT_STONE_IDOL;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ancient Stone Idol: Flash
// This spell costs {1} less to cast for each attacking creature.
// Trample
// When this creature dies, create a 6/12 colorless Construct artifact creature token with trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANCIENT_STONE_IDOL, "Ancient Stone Idol", "{10}", &["Golem"], 12, 12)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flash])
        // Every attacking creature counts, whoever controls it.
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: Some(ObjectFilter::creature().attacking()),
            condition: None,
        })
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::create_tokens(token("c18", token_ids::CONSTRUCT_6_12_COLORLESS), 1),
            )
            .with_text("When this creature dies, create a 6/12 colorless Construct artifact creature token with trample."),
        )
}
