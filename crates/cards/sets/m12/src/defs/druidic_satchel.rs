use crate::helpers::*;
use crate::ids::DRUIDIC_SATCHEL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Druidic Satchel: {2}, {T}: Reveal the top card of your library. If it's a creature card, create a 1/1 green Saproling creature token. If it's a land card, put that card onto the battlefield under your control. If it's a noncreature, nonland card, you gain 2 life.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    let is = |t| Condition::Matches {
        what: top(),
        filter: ObjectFilter::card_in_library().with_type(t),
    };
    let land = || Effect::PutOntoBattlefield {
        what: top(),
        owner_controls: false,
        tapped: false,
        counters: vec![],
        under: Some(PlayerRef::Controller),
        attached_to: None,
    };
    CardDefinition::artifact(DRUIDIC_SATCHEL, "Druidic Satchel", "{3}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                // Rule 701.20a: revealing shows the card to every player.
                Effect::Reveal(top()),
                // Each check is about the revealed card, so the land check
                // comes after the token (which leaves the library alone) and
                // the life only when neither applied (a creature land does
                // both).
                Effect::if_else(
                    is(Creature),
                    Effect::seq(vec![
                        Effect::CreateTokens {
                            player: PlayerRef::Controller,
                            token: Box::new(token("m12", token_ids::SAPROLING)),
                            count: Amount::Fixed(1),
                            tapped: false,
                            counters: vec![],
                            attached_to: None,
                        },
                        Effect::when(is(Land), land()),
                    ]),
                    Effect::if_else(is(Land), land(), Effect::when(
                        Condition::Matches {
                            what: top(),
                            filter: ObjectFilter::card_in_library(),
                        },
                        Effect::gain_life(2),
                    )),
                ),
            ]),
        )
        .with_text("{2}, {T}: Reveal the top card of your library. If it's a creature card, create a 1/1 green Saproling creature token. If it's a land card, put that card onto the battlefield under your control. If it's a noncreature, nonland card, you gain 2 life."),
    )
}
