use crate::helpers::*;
use crate::ids::BARBARIAN_GUIDES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Barbarian Guides: {2}{R}, {T}: Choose a land type. Target creature you control gains snow landwalk of the chosen type until end of turn. Return that creature to its owner's hand at the beginning of the next end step. (It can't be blocked as long as defending player controls a snow land of that type.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARBARIAN_GUIDES,
        "Barbarian Guides",
        "{2}{R}",
        &["Human", "Barbarian"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}"), Cost::Tap],
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                Effect::ChooseLandType,
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::landwalk(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .supertype(Supertype::Snow)
                            .chosen_type(),
                    ),
                ),
                at_next_end_step(Effect::ReturnToHand(Objects::Target(0))),
            ]),
        )
        .with_text("{2}{R}, {T}: Choose a land type. Target creature you control gains snow landwalk of the chosen type until end of turn. Return that creature to its owner's hand at the beginning of the next end step. (It can't be blocked as long as defending player controls a snow land of that type.)"),
    )
}
