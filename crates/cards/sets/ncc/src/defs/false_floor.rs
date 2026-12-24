use crate::helpers::*;
use crate::ids::FALSE_FLOOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// False Floor: This artifact enters tapped.
// Creatures enter tapped.
// {2}, {T}, Exile this artifact: Exile all untapped creatures. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FALSE_FLOOR, "False Floor", "{4}")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::Static(StaticAbility::EntersTapped {
            filter: ObjectFilter::creature(),
        }))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{2}"), Cost::Tap, Cost::ExileThis],
                vec![],
                Effect::exile(Objects::Matching(ObjectFilter::creature().tapped(false))),
            )
            .with_text("{2}, {T}, Exile this artifact: Exile all untapped creatures. Activate only as a sorcery."),
        )
}
