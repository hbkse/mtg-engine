use crate::helpers::*;
use crate::ids::PERCH_PROTECTION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mechanics::gift::Gift;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Perch Protection: Gift an extra turn (You may promise an opponent a gift as you cast this spell. If you do, they take an extra turn after this one.)
// Create four 2/2 blue Bird creature tokens with flying. If the gift was promised, all permanents you control phase out, and until your next turn, your life total can't change and you gain protection from everything.
// Exile Perch Protection.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PERCH_PROTECTION, "Perch Protection", "{4}{W}{W}")
        .gift(Gift::ExtraTurn)
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("blc", token_ids::BIRD_2_2_BLUE_FLYING), 4),
                Effect::when(
                    Condition::GiftPromised,
                    Effect::seq(vec![
                        // The new Birds too.
                        Effect::PhaseOut {
                            what: Objects::Matching(ObjectFilter::permanent().you_control()),
                            cant_phase_in: None,
                        },
                        Effect::UntilYourNextTurn(Box::new(Effect::grant_player_abilities(vec![
                            Ability::Static(StaticAbility::life_total_cant_change(Who::You)),
                            // Rule 702.16j: protection from everything.
                            Ability::Static(StaticAbility::you_have(Ability::ProtectionFrom(
                                ObjectFilter::in_zone(FilterZone::Any),
                            ))),
                        ]))),
                    ]),
                ),
                // Rule 608.2n: exiled as it finishes resolving.
                Effect::exile(Objects::This),
            ]),
        )
}
