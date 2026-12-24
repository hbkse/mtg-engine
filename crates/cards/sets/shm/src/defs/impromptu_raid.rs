use crate::helpers::*;
use crate::ids::IMPROMPTU_RAID;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Impromptu Raid: {2}{R/G}: Reveal the top card of your library. If it isn't a creature card, put it into your graveyard. Otherwise, put that card onto the battlefield. That creature gains haste. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::enchantment(IMPROMPTU_RAID, "Impromptu Raid", "{3}{R/G}").with_ability(
        Ability::activated(
            vec![mana("{2}{R/G}")],
            vec![],
            Effect::seq(vec![
                // Rule 701.20a: every player sees the card.
                Effect::Reveal(top()),
                Effect::if_else(
                    Condition::Matches {
                        what: top(),
                        filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                    },
                    Effect::seq(vec![
                        Effect::put_onto_battlefield(top()).named("entered"),
                        // Rule 611.2a: no duration.
                        gains_keyword_indefinitely(Objects::named("entered"), Keyword::Haste),
                        // Rules 603.7c: the creature put onto the battlefield.
                        at_next_end_step(Effect::sacrifice(Objects::named("entered"))),
                    ]),
                    // Not milling (701.17a).
                    Effect::PutIntoGraveyard(top()),
                ),
            ]),
        )
        .with_text("{2}{R/G}: Reveal the top card of your library. If it isn't a creature card, put it into your graveyard. Otherwise, put that card onto the battlefield. That creature gains haste. Sacrifice it at the beginning of the next end step."),
    )
}
