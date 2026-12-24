use crate::helpers::*;
use crate::ids::TINYBONES_BAUBLE_BURGLAR;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Tinybones, Bauble Burglar: Whenever an opponent discards a card, exile it from their graveyard with a stash counter on it. During your turn, you may play cards you don't own with stash counters on them from exile, and mana of any type can be spent to cast those spells. {3}{B}, {T}: Each opponent discards a card. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TINYBONES_BAUBLE_BURGLAR,
        "Tinybones, Bauble Burglar",
        "{1}{B}",
        &["Skeleton", "Rogue"],
        1,
        3,
    )
    .legendary()
    .with_ability(Ability::triggered(
        Trigger::discards(Who::Opponent),
        vec![],
        // Only if the card is still in the graveyard (rule 400.7).
        Effect::when(
            Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::in_zone(FilterZone::Graveyard),
            },
            Effect::seq(vec![
                Effect::exile(Objects::Triggering),
                Effect::PutCounters {
                    on: Objects::Triggering,
                    counter: named("stash"),
                    count: Amount::Fixed(1),
                },
            ]),
        ),
    ).with_text("Whenever an opponent discards a card, exile it from their graveyard with a stash counter on it."))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_exile()
            .opponent_controls()
            .with_counter(named("stash")),
        cast_only: false,
        free: false,
        once_per_type: false,
        condition: Some(Condition::YourTurn),
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    .with_ability(Ability::Static(StaticAbility::AnyManaForSpells {
        spells: ObjectFilter::in_zone(FilterZone::Any)
            .opponent_controls()
            .with_counter(named("stash")),
    }))
    .with_ability(Ability::activated_sorcery(
        vec![mana("{3}{B}"), Cost::Tap],
        vec![],
        Effect::Discard {
            player: PlayerRef::EachOpponent,
            count: Some(mtg_engine_core::effect::Amount::Fixed(1)),
        },
    ).with_text("{3}{B}, {T}: Each opponent discards a card. Activate only as a sorcery."))
}
