use crate::helpers::*;
use crate::ids::FIRE_NATION_PALACE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::Land, Supertype::Basic};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType::Red;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fire Nation Palace: This land enters tapped unless you control a basic land.
// {T}: Add {R}.
// {1}{R}, {T}: Target creature you control gains firebending 4 until end of turn. (Whenever it attacks, add {R}{R}{R}{R}. This mana lasts until end of combat.)
pub fn card() -> CardDefinition {
    CardDefinition::land(FIRE_NATION_PALACE, "Fire Nation Palace")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent()
                .with_type(Land)
                .supertype(Basic)
                .you_control(),
        )))
        .with_ability(Ability::tap_for_mana(Red))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}"), Cost::Tap],
                vec![TargetSpec::creature().you_control()],
                Effect::gain_ability(Objects::Target(0), Ability::firebending(4)),
            )
            .with_text(
                "{1}{R}, {T}: Target creature you control gains firebending 4 until end of turn.",
            ),
        )
}
