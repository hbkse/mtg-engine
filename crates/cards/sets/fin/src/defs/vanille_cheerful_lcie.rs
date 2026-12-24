use crate::helpers::*;
use crate::ids::{FANG_FEARLESS_LCIE, RAGNAROK_DIVINE_DELIVERANCE, VANILLE_CHEERFUL_LCIE};
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, ResolutionCost, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Vanille, Cheerful l'Cie: When Vanille enters, mill two cards, then return a permanent card from your graveyard to your hand.
// At the beginning of your first main phase, if you both own and control Vanille and a creature named Fang, Fearless l'Cie, you may pay {3}{B}{G}. If you do, exile them, then meld them into Ragnarok, Divine Deliverance.
pub fn card() -> CardDefinition {
    let fang = || ObjectFilter::creature().named("Fang, Fearless l'Cie");
    CardDefinition::creature(
        VANILLE_CHEERFUL_LCIE,
        "Vanille, Cheerful l'Cie",
        "{3}{G}",
        &["Human", "Cleric"],
        3,
        2,
    )
    .legendary()
    .melds_with(FANG_FEARLESS_LCIE, RAGNAROK_DIVINE_DELIVERANCE)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(2),
                },
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Graveyard,
                    filter: permanent_card(FilterZone::Graveyard).you_own(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_text("When Vanille enters, mill two cards, then return a permanent card from your graveyard to your hand."),
    )
    .with_ability(
        // Rules 505.1a / 603.4 / 713.1a: the first main phase is the
        // precombat one; the intervening "if" is checked again as it
        // resolves.
        Ability::triggered_if(
            Trigger::step_begins(Step::PrecombatMain, Who::You),
            you_own_and_control_this_and(fang()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{3}{B}{G}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::meld_with(
                    fang().you_own().you_control(),
                ))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your first main phase, if you both own and control Vanille and a creature named Fang, Fearless l'Cie, you may pay {3}{B}{G}. If you do, exile them, then meld them into Ragnarok, Divine Deliverance."),
    )
}
