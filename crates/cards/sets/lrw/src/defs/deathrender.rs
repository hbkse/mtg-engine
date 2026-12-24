use crate::ids::DEATHRENDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Deathrender: Equipped creature gets +2/+2.
// Whenever equipped creature dies, you may put a creature card from your hand onto the battlefield and attach this Equipment to it.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(DEATHRENDER, "Deathrender", "{4}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached()),
                vec![],
                Effect::seq(vec![
                    // "You may": nothing chosen puts nothing onto the battlefield.
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::Controller),
                        filter: ObjectFilter::card_in_hand().with_type(CardType::Creature),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }.named("taken"),
                    Effect::Attach {
                        what: Objects::This,
                        to: Objects::named("taken"),
                    },
                ]),
            )
            .with_text("Whenever equipped creature dies, you may put a creature card from your hand onto the battlefield and attach this Equipment to it."),
        )
}
