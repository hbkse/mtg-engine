use crate::helpers::*;
use crate::ids::VALKYRIES_SWORD;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Valkyrie's Sword: When this Equipment enters, you may pay {4}{W}. If you do, create a 4/4 white Angel Warrior creature token with flying and vigilance, then attach this Equipment to it.
// Equipped creature gets +2/+1.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(VALKYRIES_SWORD, "Valkyrie's Sword", "{1}{W}", "{3}")
        .with_ability(
            Ability::when_enters(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{4}{W}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::create_tokens(
                        token("khm", token_ids::ANGEL_WARRIOR_4_4_WHITE_FLYING_VIGILANCE),
                        1,
                    ).named("created"),
                    Effect::Attach {
                        what: Objects::This,
                        to: Objects::named("created"),
                    },
                ]))),
                otherwise: None,
            })
            .with_text("When this Equipment enters, you may pay {4}{W}. If you do, create a 4/4 white Angel Warrior creature token with flying and vigilance, then attach this Equipment to it."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
}
