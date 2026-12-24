use crate::ids::STARWINDER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Starwinder: Whenever a creature you control deals combat damage to a player, you may draw that many cards.
// Warp {2}{U}{U} (You may cast this card from your hand for its warp cost. Exile this creature at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STARWINDER,
        "Starwinder",
        "{5}{U}{U}",
        &["Leviathan"],
        7,
        7,
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::creature().you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::EventAmount,
                }),
            },
        )
        .with_text("Whenever a creature you control deals combat damage to a player, you may draw that many cards."),
    )
    .with_ability(Ability::warp("{2}{U}{U}"))
}
