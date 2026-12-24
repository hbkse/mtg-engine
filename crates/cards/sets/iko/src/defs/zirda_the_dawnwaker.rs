use crate::helpers::*;
use crate::ids::ZIRDA_THE_DAWNWAKER;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mechanics::companion::CompanionCondition;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Zirda, the Dawnwaker: Companion — Each permanent card in your starting deck has an activated ability. (If this card is your chosen companion, you may put it into your hand from outside the game for {3} as a sorcery.)
// Abilities you activate that aren't mana abilities cost {2} less to activate. This effect can't reduce the mana in that cost to less than one mana.
// {1}, {T}: Target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZIRDA_THE_DAWNWAKER,
        "Zirda, the Dawnwaker",
        "{1}{R/W}{R/W}",
        &["Elemental", "Fox"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::companion(CompanionCondition::EachCard {
        cards: permanent_card(FilterZone::Any),
        must: ObjectFilter::in_zone(FilterZone::Any).with_activated_abilities(1, true),
    }))
    // Rules 602.2b / 601.2f / 605.1a.
    .with_ability(Ability::Static(
        StaticAbility::activation_cost_reduction(
            ObjectFilter::in_zone(FilterZone::Any),
            Amount::Fixed(2),
        )
        .unless_mana_abilities()
        .activated_by(Who::You)
        .leaving_at_least(1),
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("{1}, {T}: Target creature can't block this turn."),
    )
}
