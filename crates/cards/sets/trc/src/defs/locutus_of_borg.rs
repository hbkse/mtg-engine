use crate::helpers::*;
use crate::ids::LOCUTUS_OF_BORG;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::Predicate;

// Locutus of Borg: Lifelink
// Artifact creatures you control have "Whenever this creature deals combat damage to a player, create a 1/1 colorless Borg artifact creature token."
pub fn card() -> CardDefinition {
    let artifact_creatures =
        || creatures_you_control().with(Predicate::Type(vec![CardType::Artifact]));
    CardDefinition::creature(
        LOCUTUS_OF_BORG,
        "Locutus of Borg",
        "{1}{W}{U}{B}",
        &["Borg"],
        3,
        3,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: artifact_creatures(),
        ability: Box::new(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::create_tokens(token("trc", token_ids::BORG), 1),
            )
            .with_text("Whenever this creature deals combat damage to a player, create a 1/1 colorless Borg artifact creature token."),
        ),
    }))
}
