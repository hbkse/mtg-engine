use crate::ids::CEMETERY_GATEKEEPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Cemetery Gatekeeper: First strike
// When this creature enters, exile a card from a graveyard.
// Whenever a player plays a land or casts a spell, if it shares a card type with the exiled card, this creature deals 2 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CEMETERY_GATEKEEPER, "Cemetery Gatekeeper", "{1}{R}", &["Vampire"], 2, 1)
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![],
        Effect::seq(vec![
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::card_in_graveyard(),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }.named("chosen"),
            Effect::ExileWithSource(Objects::named("chosen")),
        ]),
    )
    .with_text("When this creature enters, exile a card from a graveyard."))
    .with_ability(Ability::triggered_if(
        Trigger::AnyOf(vec![
            Trigger::On(EventFilter::new(EventKind::LandPlayed)),
            Trigger::casts(Who::Any, ObjectFilter::spell()),
        ]),
        Condition::Matches {
            what: Objects::Triggering,
            filter: ObjectFilter::in_zone(FilterZone::Any).shares(
                SharedQuality::CardType,
                ObjectFilter::card_in_exile().exiled_with_source(),
            ),
        },
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Players(PlayerRef::Triggering),
            amount: Amount::Fixed(2),
        },
    )
    .with_text("Whenever a player plays a land or casts a spell, if it shares a card type with the exiled card, this creature deals 2 damage to that player."))
}
