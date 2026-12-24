use crate::ids::BAZAAR_KROVOD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bazaar Krovod: Whenever this creature attacks, another target attacking creature gets +0/+2 until end of turn. Untap that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BAZAAR_KROVOD, "Bazaar Krovod", "{4}{W}", &["Beast"], 2, 5).with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(ObjectFilter::creature().attacking().other())],
            Effect::seq(vec![Effect::pump(0, 0, 2), Effect::Untap(Objects::Target(0))]),
        )
        .with_text("Whenever this creature attacks, another target attacking creature gets +0/+2 until end of turn. Untap that creature."),
    )
}
