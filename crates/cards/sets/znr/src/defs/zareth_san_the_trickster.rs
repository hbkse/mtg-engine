use crate::helpers::*;
use crate::ids::ZARETH_SAN_THE_TRICKSTER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, TargetSpec};

// Zareth San, the Trickster: Flash
// {2}{U}{B}, Return an unblocked attacking Rogue you control to its owner's hand: Put this card from your hand onto the battlefield tapped and attacking.
// Whenever Zareth San deals combat damage to a player, you may put target permanent card from that player's graveyard onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZARETH_SAN_THE_TRICKSTER,
        "Zareth San, the Trickster",
        "{3}{U}{B}",
        &["Merfolk", "Rogue"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Flash])
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{U}{B}"),
                Cost::return_permanent(
                    ObjectFilter::permanent().you_control()
                        .subtype("Rogue")
                        .attacking()
                        .unblocked(),
                ),
            ],
            vec![],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Matching(ObjectFilter::this_card_in_hand()),
                    owner_controls: false,
                    tapped: true,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                }.named("entered"),
                Effect::PutIntoCombatAttacking(Objects::named("entered")),
            ]),
        )
        .with_text("{2}{U}{B}, Return an unblocked attacking Rogue you control to its owner's hand: Put this card from your hand onto the battlefield tapped and attacking."),
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard).owned_by(ControllerFilter::TriggeringPlayer),
            )],
            Effect::Optional {
                effect: Box::new(Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: Some(mtg_engine_core::effect::PlayerRef::Controller),
                    attached_to: None,
                }),
            },
        )
        .with_text("Whenever Zareth San deals combat damage to a player, you may put target permanent card from that player's graveyard onto the battlefield under your control."),
    )
}
