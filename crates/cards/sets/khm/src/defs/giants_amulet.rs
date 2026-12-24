use crate::helpers::*;
use crate::ids::GIANTS_AMULET;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Giant's Amulet: When this Equipment enters, you may pay {3}{U}. If you do, create a 4/4 blue Giant Wizard creature token, then attach this Equipment to it.
// Equipped creature gets +0/+1 and has "This creature has hexproof as long as it's untapped."
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(GIANTS_AMULET, "Giant's Amulet", "{U}", "{2}")
        .with_ability(
            Ability::when_enters(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{3}{U}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::create_tokens(token("khm", token_ids::GIANT_WIZARD), 1).named("created"),
                    Effect::Attach {
                        what: Objects::This,
                        to: Objects::named("created"),
                    },
                ]))),
                otherwise: None,
            })
            .with_text("When this Equipment enters, you may pay {3}{U}. If you do, create a 4/4 blue Giant Wizard creature token, then attach this Equipment to it."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 1))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::as_long_as(
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::attached_self().tapped(false),
                },
                StaticAbility::GrantAbility {
                    filter: ObjectFilter::attached_self(),
                    ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
                },
            )),
        }))
}
