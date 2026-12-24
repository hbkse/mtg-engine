use crate::helpers::*;
use crate::ids::RAKAVOLVER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Rakavolver: Kicker {1}{W} and/or {U} (You may pay an additional {1}{W} and/or {U} as you cast this spell.)
// If this creature was kicked with its {1}{W} kicker, it enters with two +1/+1 counters on it and with "Whenever this creature deals damage, you gain that much life."
// If this creature was kicked with its {U} kicker, it enters with a +1/+1 counter on it and with flying.
pub fn card() -> CardDefinition {
    let card = CardDefinition::creature(RAKAVOLVER, "Rakavolver", "{2}{R}", &["Volver"], 2, 2)
        .with_ability(Ability::kicker("{1}{W}"))
        .with_ability(Ability::kicker("{U}"));
    // Rule 702.33f: each is linked to its own kicker.
    let card = enters_kicked_with(
        card,
        Condition::KickedWith(0),
        Amount::Fixed(2),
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
    );
    enters_kicked_with(
        card,
        Condition::KickedWith(1),
        Amount::Fixed(1),
        Ability::Keyword(Keyword::Flying),
    )
}
