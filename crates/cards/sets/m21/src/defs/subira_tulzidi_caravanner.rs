use crate::helpers::*;
use crate::ids::SUBIRA_TULZIDI_CARAVANNER;
use mtg_engine_core::ability::{
    Ability, Cost, DamageRecipient, Keyword::Haste, Restriction, Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Subira, Tulzidi Caravanner: Haste
// {1}: Another target creature with power 2 or less can't be blocked this turn.
// {1}{R}, {T}, Discard your hand: Until end of turn, whenever a creature you control with power 2 or less deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUBIRA_TULZIDI_CARAVANNER,
        "Subira, Tulzidi Caravanner",
        "{2}{R}",
        &["Human", "Shaman"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Haste])
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().max_power(2).other(),
            )],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("{1}: Another target creature with power 2 or less can't be blocked this turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}"), Cost::Tap, Cost::DiscardHand],
            vec![],
            // Rule 603.7b: a delayed trigger with a stated duration.
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::deals_damage(
                    ObjectFilter::creature().you_control().max_power(2),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ))),
                Effect::draw(1),
            ),
        )
        .with_text("{1}{R}, {T}, Discard your hand: Until end of turn, whenever a creature you control with power 2 or less deals combat damage to a player, draw a card."),
    )
}
