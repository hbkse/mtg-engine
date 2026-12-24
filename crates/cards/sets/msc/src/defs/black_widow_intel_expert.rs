use crate::ids::BLACK_WIDOW_INTEL_EXPERT;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Black Widow, Intel Expert: First strike
// Whenever Black Widow deals combat damage to an opponent, you and that player each draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLACK_WIDOW_INTEL_EXPERT,
        "Black Widow, Intel Expert",
        "{2}{W}",
        &["Human", "Spy", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            Effect::seq(vec![
                Effect::draw(2),
                Effect::DrawCards {
                    player: PlayerRef::Triggering,
                    count: Amount::Fixed(2),
                },
            ]),
        )
        .with_text("Whenever Black Widow deals combat damage to an opponent, you and that player each draw two cards."),
    )
}
