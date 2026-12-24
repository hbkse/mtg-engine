use crate::ids::PORTAL_MAGE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Portal Mage: Flash
// When this creature enters during the declare attackers step, you may reselect which player or permanent target attacking creature is attacking. (It can't attack its controller or their permanents.)
// Rule 508.7: choosing what it already attacks is not reselecting.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PORTAL_MAGE, "Portal Mage", "{2}{U}", &["Human", "Wizard"], 2, 2)
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered_if(
                mtg_engine_core::ability::Trigger::this_enters(),
                mtg_engine_core::effect::Condition::DuringStep(mtg_engine_core::turn::Step::DeclareAttackers),
                vec![mtg_engine_core::target::TargetSpec::object(
                    mtg_engine_core::target::ObjectFilter::creature().attacking(),
                )],
                Effect::ReselectAttacked(mtg_engine_core::effect::Objects::Target(0)),
            )
            .with_text("When this creature enters during the declare attackers step, you may reselect which player or permanent target attacking creature is attacking."),
        )
}
