use crate::ids::PRISMATIC_BOON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Prismatic Boon: Choose a color. X target creatures gain protection from the chosen color until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PRISMATIC_BOON, "Prismatic Boon", "{X}{W}{U}").spell(
        vec![TargetSpec::creature().exactly(Amount::X)],
        Effect::seq(vec![
            Effect::ChooseColor,
            Effect::gain_ability(
                Objects::EachTarget,
                Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
            ),
        ]),
    )
}
