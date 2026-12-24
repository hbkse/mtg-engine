use crate::helpers::*;
use crate::ids::PURPHOROS_BRONZE_BLOODED;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Purphoros, Bronze-Blooded: Indestructible
// As long as your devotion to red is less than five, Purphoros isn't a creature.
// Other creatures you control have haste.
// {2}{R}: You may put a red creature card or an artifact creature card from your hand onto the battlefield. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PURPHOROS_BRONZE_BLOODED,
        "Purphoros, Bronze-Blooded",
        "{4}{R}",
        &["God"],
        7,
        6,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Indestructible])
    .with_ability(god(vec![Color::Red], 5))
    .with_ability(Ability::grant(creatures_you_control().other(), Keyword::Haste))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}")],
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand()
                        .with_type(CardType::Creature)
                        .any_of(vec![
                            ObjectFilter::card_in_hand().color(Color::Red),
                            ObjectFilter::card_in_hand().with_type(CardType::Artifact),
                        ]),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                // Rule 603.7c: only if a card was put onto the battlefield.
                Effect::when(
                    Condition::Happened {
                        event: EventFilter::new(EventKind::ZoneChange)
                            .from(FilterZone::Hand)
                            .to(FilterZone::Battlefield),
                        window: Window::ThisResolution,
                    },
                    at_next_end_step(Effect::sacrifice(Objects::named("taken"))),
                ),
            ]),
        )
        .with_text("{2}{R}: You may put a red creature card or an artifact creature card from your hand onto the battlefield. Sacrifice it at the beginning of the next end step."),
    )
}
