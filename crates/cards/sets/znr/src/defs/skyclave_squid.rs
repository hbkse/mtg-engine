use crate::helpers::*;
use crate::ids::SKYCLAVE_SQUID;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Skyclave Squid: Defender
// Landfall — Whenever a land you control enters, this creature can attack this turn as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKYCLAVE_SQUID, "Skyclave Squid", "{1}{U}", &["Squid"], 3, 2)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![],
                // Rule 702.3b.
                Effect::gain_ability(
                    Objects::This,
                    Ability::Static(StaticAbility::AttackAsThoughNoDefender {
                        filter: ObjectFilter::attached_self(),
                    }),
                ),
            )
            .with_text("Landfall — Whenever a land you control enters, this creature can attack this turn as though it didn't have defender."),
        )
}
