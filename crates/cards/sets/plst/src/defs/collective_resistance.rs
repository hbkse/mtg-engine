use crate::ids::COLLECTIVE_RESISTANCE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Collective Resistance: Escalate {G} (Pay this cost for each mode chosen beyond the first.)
// Choose one or more —
// • Destroy target artifact.
// • Destroy target enchantment.
// • Target creature gains hexproof and indestructible until end of turn.
pub fn card() -> CardDefinition {
    let of_type = |t| vec![TargetSpec::object(ObjectFilter::permanent().with_type(t))];
    CardDefinition::instant(COLLECTIVE_RESISTANCE, "Collective Resistance", "{1}{G}")
        .modal_choose(
            3,
            false,
            vec![
                (
                    of_type(CardType::Artifact),
                    Effect::Destroy(Objects::Target(0)),
                ),
                (
                    of_type(CardType::Enchantment),
                    Effect::Destroy(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::creature()],
                    Effect::seq(vec![
                        Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
                        Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
                    ]),
                ),
            ],
        )
        .choosing_at_least(1)
        .escalate("{G}")
}
