use crate::ids::STREET_SPASM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Street Spasm: Street Spasm deals X damage to target creature without flying you don't control.
// Overload {X}{X}{R}{R} (You may cast this spell for its overload cost. If you do, change "target" in its text to "each.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(STREET_SPASM, "Street Spasm", "{X}{R}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .without_keyword(Keyword::Flying)
                    .opponent_controls(),
            )],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
        )
        .with_overload(
            "{X}{X}{R}{R}",
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(
                    ObjectFilter::creature()
                        .without_keyword(Keyword::Flying)
                        .opponent_controls(),
                ),
                amount: Amount::X,
            },
        )
}
