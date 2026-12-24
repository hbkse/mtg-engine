use crate::helpers::*;
use crate::ids::BA_SING_SE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::Land, Supertype::Basic};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::Green;
use mtg_engine_core::target::ObjectFilter;

// Ba Sing Se: This land enters tapped unless you control a basic land.
// {T}: Add {G}.
// {2}{G}, {T}: Earthbend 2. Activate only as a sorcery. (Target land you control becomes a 0/0 creature with haste that's still a land. Put two +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)
pub fn card() -> CardDefinition {
    CardDefinition::land(BA_SING_SE, "Ba Sing Se")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent()
                .with_type(Land)
                .supertype(Basic)
                .you_control(),
        )))
        .with_ability(Ability::tap_for_mana(Green))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{2}{G}"), Cost::Tap],
                vec![land_you_control()],
                Effect::earthbend(0, 2),
            )
            .with_text("{2}{G}, {T}: Earthbend 2. Activate only as a sorcery."),
        )
}
