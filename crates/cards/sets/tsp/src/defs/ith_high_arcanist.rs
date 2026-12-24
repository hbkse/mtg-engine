use crate::ids::ITH_HIGH_ARCANIST;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ith, High Arcanist: Vigilance
// {T}: Untap target attacking creature. Prevent all combat damage that would be dealt to and dealt by that creature this turn.
// Suspend 4—{W}{U}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ITH_HIGH_ARCANIST,
        "Ith, High Arcanist",
        "{5}{W}{U}",
        &["Human", "Wizard"],
        3,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                DamageShield::to(DamageTo::Target(0)).combat().effect(),
                DamageShield::dealt_by(Objects::Target(0)).combat().effect(),
            ]),
        )
        .with_text("{T}: Untap target attacking creature. Prevent all combat damage that would be dealt to and dealt by that creature this turn."),
    )
    .suspend(4, "{W}{U}")
}
