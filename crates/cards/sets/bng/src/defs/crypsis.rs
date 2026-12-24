use crate::ids::CRYPSIS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Crypsis: Target creature you control gains protection from creatures your opponents control until end of turn. Untap it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CRYPSIS, "Crypsis", "{1}{U}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::until_end_of_turn(
                Objects::Target(0),
                mtg_engine_core::state::ContinuousEffectKind::GainAbility(Box::new(
                    Ability::ProtectionFrom(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(CardType::Creature)
                            .opponent_controls(),
                    ),
                )),
            ),
            Effect::Untap(Objects::Target(0)),
        ]),
    )
}
