use crate::ids::MINION_OF_THE_MIGHTY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Minion of the Mighty: Menace
// Pack tactics — Whenever this creature attacks, if you attacked with creatures with total power 6 or greater this combat, you may put a Dragon creature card from your hand onto the battlefield tapped and attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINION_OF_THE_MIGHTY,
        "Minion of the Mighty",
        "{R}",
        &["Kobold"],
        0,
        1,
    )
    .with_keywords(&[Keyword::Menace])
    // Rules 207.2c / 603.4 / 508.4.
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::attacked_with_total_power(6),
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    add_to_chosen: false,
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_hand()
                        .you_own()
                        .with_type(CardType::Creature)
                        .subtype("Dragon"),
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
                Effect::PutIntoCombatAttacking(Objects::named("entered")),
            ]),
        )
        .with_text("Pack tactics — Whenever this creature attacks, if you attacked with creatures with total power 6 or greater this combat, you may put a Dragon creature card from your hand onto the battlefield tapped and attacking."),
    )
}
