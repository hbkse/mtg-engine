use crate::helpers::*;
use crate::ids::ELVEN_BOW;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Elven Bow: When this Equipment enters, you may pay {2}. If you do, create a 1/1 green Elf Warrior creature token, then attach this Equipment to it.
// Equipped creature gets +1/+2 and has reach.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(ELVEN_BOW, "Elven Bow", "{G}", "{3}")
        .with_ability(
            Ability::when_enters(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::create_tokens(token("khm", token_ids::ELF_WARRIOR_1_1_GREEN), 1).named("created"),
                    Effect::Attach {
                        what: Objects::This,
                        to: Objects::named("created"),
                    },
                ]))),
                otherwise: None,
            })
            .with_text("When this Equipment enters, you may pay {2}. If you do, create a 1/1 green Elf Warrior creature token, then attach this Equipment to it."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Reach))
}
