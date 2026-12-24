use crate::helpers::*;
use crate::ids::TEFERIS_PROTECTION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Teferi's Protection: Until your next turn, your life total can't change and you gain protection from everything. All permanents you control phase out. (While they're phased out, they're treated as though they don't exist. They phase in before you untap during your untap step.)
// Exile Teferi's Protection.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TEFERIS_PROTECTION, "Teferi's Protection", "{2}{W}").spell(
        vec![],
        Effect::seq(vec![
            // Rules 119.7-119.8; 702.16: protection from every source.
            Effect::UntilYourNextTurn(Box::new(Effect::grant_player_abilities(vec![
                Ability::Static(StaticAbility::life_total_cant_change(Who::You)),
                Ability::Static(StaticAbility::you_have(Ability::ProtectionFrom(
                    ObjectFilter::in_zone(FilterZone::Any),
                ))),
            ]))),
            Effect::phase_out(Objects::Matching(ObjectFilter::permanent().you_control())),
            Effect::exile(Objects::This),
        ]),
    )
}
