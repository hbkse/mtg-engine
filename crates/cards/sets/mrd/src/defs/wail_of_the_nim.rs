use crate::helpers::*;
use crate::ids::WAIL_OF_THE_NIM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Wail of the Nim: Choose one —
// • Regenerate each creature you control.
// • Wail of the Nim deals 1 damage to each creature and each player.
// Entwine {B} (Choose both if you pay the entwine cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(WAIL_OF_THE_NIM, "Wail of the Nim", "{2}{B}")
        .with_ability(Ability::entwine("{B}"))
        .modal(vec![
            (
                vec![],
                Effect::regenerate(Objects::Matching(creatures_you_control())),
            ),
            (
                vec![],
                Effect::damage(
                    1,
                    DamageTo::Several(vec![
                        DamageTo::Each(ObjectFilter::creature()),
                        DamageTo::Players(PlayerRef::EachPlayer),
                    ]),
                ),
            ),
        ])
}
