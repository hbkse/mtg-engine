use crate::ids::WHISPERING_SPECTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Whispering Specter: Flying
// Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// Whenever this creature deals combat damage to a player, you may sacrifice it. If you do, that player discards a card for each poison counter they have.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHISPERING_SPECTER,
        "Whispering Specter",
        "{1}{B}{B}",
        &["Phyrexian", "Specter"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Infect])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::attached_self(),
                },
                then: Some(Box::new(Effect::Discard {
                    player: PlayerRef::Triggering,
                    count: Some(Amount::poison_counters(PlayerRef::Triggering)),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, you may sacrifice it. If you do, that player discards a card for each poison counter they have."),
    )
}
