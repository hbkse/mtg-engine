use crate::ids::HEDGE_SHREDDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Hedge Shredder: Whenever this Vehicle attacks, you may mill two cards.
// Whenever one or more land cards are put into your graveyard from your library, put them onto the battlefield tapped.
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HEDGE_SHREDDER, "Hedge Shredder", "{2}{G}{G}")
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 5)
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(2),
                    }),
                },
            )
            .with_text("Whenever this Vehicle attacks, you may mill two cards."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::ZoneChange)
                        .from(FilterZone::Library)
                        .to(FilterZone::Graveyard)
                        .object(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .you_own()
                                .with_type(CardType::Land),
                        ),
                ),
                vec![],
                Effect::PutOntoBattlefield {
                    what: Objects::named("them"),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: true,
                    counters: vec![],
                },
            )
            .with_text("Whenever one or more land cards are put into your graveyard from your library, put them onto the battlefield tapped."),
        )
        .with_ability(Ability::crew(1))
}
