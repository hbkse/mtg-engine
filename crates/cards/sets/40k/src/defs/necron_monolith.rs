use crate::helpers::*;
use crate::ids::NECRON_MONOLITH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Necron Monolith: Flying, indestructible
// Eternity Gate — Whenever this Vehicle attacks, mill three cards. For each creature card milled this way, create a 2/2 black Necron Warrior artifact creature token.
// Crew 4 (Tap any number of creatures you control with total power 4 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NECRON_MONOLITH, "Necron Monolith", "{7}")
        .with_subtypes(&["Vehicle"])
        .with_pt(7, 7)
        .with_keywords(&[Keyword::Flying, Keyword::Indestructible])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(3),
                    }
                    .named("milled"),
                    // Rule 701.17c: the milled cards, wherever they went.
                    Effect::create_tokens_for(
                        PlayerRef::Controller,
                        token("40k", token_ids::NECRON_WARRIOR),
                        count(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .with_type(CardType::Creature)
                                .among(Objects::named("milled")),
                        ),
                    ),
                ]),
            )
            .with_text("Eternity Gate — Whenever this Vehicle attacks, mill three cards. For each creature card milled this way, create a 2/2 black Necron Warrior artifact creature token."),
        )
        .with_ability(Ability::crew(4))
}
