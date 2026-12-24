use crate::ids::INFESTING_RADROACH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::*;

// Infesting Radroach: Flying
// This creature can't block.
// Whenever this creature deals combat damage to a player, they get that many rad counters.
// Whenever an opponent mills a nonland card, if this creature is in your graveyard, you may return it to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(INFESTING_RADROACH, "Infesting Radroach", "{2}{B}", &["Insect", "Mutant"], 2, 2)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::Static(StaticAbility::Restriction {
    filter: ObjectFilter::attached_self(),
    restriction: Restriction::CantBlock,
}))
.with_ability(
    Ability::triggered(
        Trigger::this_deals_combat_damage_to_player(),
        vec![],
        Effect::rad_counters(PlayerRef::Triggering, Amount::EventAmount),
    )
    .with_text("Whenever this creature deals combat damage to a player, they get that many rad counters."),
)
// Rule 603.4: "if this creature is in your graveyard", checked again as it
// resolves.
.with_ability(
    Ability::triggered_from_graveyard(
        Trigger::On(EventFilter::milled(
            Who::Opponent,
            ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
        )),
        Some(Condition::this_card_in_your_graveyard()),
        vec![],
        Effect::Optional { effect: Box::new(Effect::ReturnToHand(Objects::This)) },
    )
    .with_text("Whenever an opponent mills a nonland card, if this creature is in your graveyard, you may return it to your hand."),
)
}
