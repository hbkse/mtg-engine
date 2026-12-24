use crate::helpers::*;
use crate::ids::MYTH_UNBOUND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Myth Unbound: Your commander costs {1} less to cast for each time it's been cast from the command zone this game.
// Whenever your commander is put into the command zone from anywhere, draw a card.
pub fn card() -> CardDefinition {
    // Rule 903.3: "your commander" is the commander of your deck, whoever
    // casts it (the ruling); outside a Commander game there is none. The
    // reduction is given to each player for the spells they cast, "you"
    // being that player: your own spells, and an opponent's that you own.
    let costs_less = |owner: ControllerFilter| StaticAbility::CostReductionBy {
        spells: ObjectFilter::spell().commander().owned_by(owner),
        // "Each time it's been cast": this commander, not a partner.
        amount: Amount::CountEvents {
            event: EventFilter::cast(
                Who::Any,
                ObjectFilter::spell()
                    .commander()
                    .owned_by(owner)
                    .same_card_as(Objects::Affected),
            )
            .from(FilterZone::Command),
            window: Window::ThisGame,
        },
    };
    CardDefinition::enchantment(MYTH_UNBOUND, "Myth Unbound", "{2}{G}")
        .with_ability(Ability::Static(costs_less(ControllerFilter::You)))
        .with_ability(Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::Opponent,
            ability: Box::new(costs_less(ControllerFilter::Opponent)),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::ZoneChange)
                        .to(FilterZone::Command)
                        .object(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .commander()
                                .owned_by(ControllerFilter::You),
                        ),
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text(
                "Whenever your commander is put into the command zone from anywhere, draw a card.",
            ),
        )
}
