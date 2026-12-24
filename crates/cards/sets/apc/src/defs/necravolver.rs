use crate::helpers::*;
use crate::ids::NECRAVOLVER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Necravolver: Kicker {1}{G} and/or {W} (You may pay an additional {1}{G} and/or {W} as you cast this spell.)
// If this creature was kicked with its {1}{G} kicker, it enters with two +1/+1 counters on it and with trample.
// If this creature was kicked with its {W} kicker, it enters with a +1/+1 counter on it and with "Whenever this creature deals damage, you gain that much life."
pub fn card() -> CardDefinition {
    let card = CardDefinition::creature(NECRAVOLVER, "Necravolver", "{2}{B}", &["Volver"], 2, 2)
        .with_ability(Ability::kicker("{1}{G}"))
        .with_ability(Ability::kicker("{W}"));
    // Rule 702.33f: each is linked to its own kicker.
    let card = enters_kicked_with(
        card,
        Condition::KickedWith(0),
        Amount::Fixed(2),
        Ability::Keyword(Keyword::Trample),
    );
    enters_kicked_with(
        card,
        Condition::KickedWith(1),
        Amount::Fixed(1),
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Anything,
            ),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever this creature deals damage, you gain that much life."),
    )
}
