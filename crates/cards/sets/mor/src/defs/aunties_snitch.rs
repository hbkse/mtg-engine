use crate::ids::AUNTIES_SNITCH;
use mtg_engine_core::ability::{
    Ability, DamageRecipient, Restriction, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Auntie's Snitch: This creature can't block.
// Prowl {1}{B} (You may cast this for its prowl cost if you dealt combat damage to a player this turn with a Goblin or Rogue.)
// Whenever a Goblin or Rogue you control deals combat damage to a player, if this card is in your graveyard, you may return this card to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AUNTIES_SNITCH,
        "Auntie's Snitch",
        "{2}{B}",
        &["Goblin", "Rogue"],
        3,
        1,
    )
    // Rule 509.1b.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(Ability::prowl("{1}{B}"))
    .with_ability(
        // Rule 113.6k: it triggers only while this card is in the
        // graveyard.
        Ability::triggered_from_graveyard(
            Trigger::deals_damage(
                ObjectFilter::permanent()
                    .subtype("Goblin")
                    .subtype("Rogue")
                    .you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            // Rule 603.4: checked again as it resolves.
            Some(Condition::this_card_in_your_graveyard()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::This)),
            },
        )
        .with_text("Whenever a Goblin or Rogue you control deals combat damage to a player, if this card is in your graveyard, you may return this card to your hand."),
    )
}
