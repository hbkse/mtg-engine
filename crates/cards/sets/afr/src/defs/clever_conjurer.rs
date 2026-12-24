use crate::ids::CLEVER_CONJURER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Clever Conjurer: Mage Hand — {T}: Untap target permanent not named Clever Conjurer. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CLEVER_CONJURER, "Clever Conjurer", "{2}{U}", &["Gnome", "Wizard"], 2, 3)
    .with_ability(Ability::activated_sorcery(
        vec![Cost::Tap],
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .except(ObjectFilter::in_zone(FilterZone::Any).named("Clever Conjurer")),
        )],
        Effect::Untap(Objects::Target(0)),
    )
    .with_text("Mage Hand — {T}: Untap target permanent not named Clever Conjurer. Activate only as a sorcery."))
}
