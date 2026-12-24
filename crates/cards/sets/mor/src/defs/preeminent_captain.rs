use crate::ids::PREEMINENT_CAPTAIN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Preeminent Captain: First strike (This creature deals combat damage before creatures without first strike.)
// Whenever this creature attacks, you may put a Soldier creature card from your hand onto the battlefield tapped and attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PREEMINENT_CAPTAIN,
        "Preeminent Captain",
        "{2}{W}",
        &["Kithkin", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            // "You may": choosing none puts nothing onto the battlefield.
            Effect::ChooseObjects {
                add_to_chosen: false,
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::card_in_hand()
                    .you_own()
                    .with_type(CardType::Creature)
                    .subtype("Soldier"),
                count: Amount::Fixed(1),
                per_type: false,
                up_to: true,
                together: vec![],
            }.named("chosen"),
            Effect::PutOntoBattlefield {
                what: Objects::named("chosen"),
                owner_controls: false,
                tapped: true,
                counters: vec![],
                under: None,
                attached_to: None,
            }.named("entered"),
            // Rule 508.4: it enters attacking; it was never declared as an
            // attacker.
            Effect::PutIntoCombatAttacking(Objects::named("entered")),
        ]))
        .with_text("Whenever this creature attacks, you may put a Soldier creature card from your hand onto the battlefield tapped and attacking."),
    )
}
