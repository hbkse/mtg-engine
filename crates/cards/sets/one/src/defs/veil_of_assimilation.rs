use crate::helpers::*;
use crate::ids::VEIL_OF_ASSIMILATION;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Veil of Assimilation: Whenever this artifact or another artifact you control enters, target creature you control gets +1/+1 and gains vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VEIL_OF_ASSIMILATION, "Veil of Assimilation", "{1}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                ),
                vec![TargetSpec::creature().you_control()],
                pump_and_grant(0, 1, 1, Keyword::Vigilance),
            )
            .with_text("Whenever this artifact or another artifact you control enters, target creature you control gets +1/+1 and gains vigilance until end of turn."),
        )
}
