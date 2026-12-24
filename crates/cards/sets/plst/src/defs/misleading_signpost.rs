use crate::ids::MISLEADING_SIGNPOST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Misleading Signpost: Flash
// When this artifact enters during the declare attackers step, you may reselect which player or permanent target attacking creature is attacking. (It can't attack its controller or their permanents.)
// {T}: Add {U}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MISLEADING_SIGNPOST, "Misleading Signpost", "{2}{U}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            // Rule 508.7: choosing what it already attacks is not reselecting.
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::DuringStep(Step::DeclareAttackers),
                vec![TargetSpec::object(ObjectFilter::creature().attacking())],
                Effect::ReselectAttacked(Objects::Target(0)),
            )
            .with_text("When this artifact enters during the declare attackers step, you may reselect which player or permanent target attacking creature is attacking."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::Blue))
}
