use crate::helpers::*;
use crate::ids::DRAUGRS_HELM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Draugr's Helm: When this Equipment enters, you may pay {2}{B}. If you do, create a 2/2 black Zombie Berserker creature token, then attach this Equipment to it.
// Equipped creature gets +2/+2 and has menace.
// Equip {4}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(DRAUGRS_HELM, "Draugr's Helm", "{1}{B}", "{4}")
        .with_ability(
            Ability::when_enters(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}{B}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::create_tokens(token("khm", token_ids::ZOMBIE_BERSERKER), 1).named("created"),
                    Effect::Attach {
                        what: Objects::This,
                        to: Objects::named("created"),
                    },
                ]))),
                otherwise: None,
            })
            .with_text("When this Equipment enters, you may pay {2}{B}. If you do, create a 2/2 black Zombie Berserker creature token, then attach this Equipment to it."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Menace))
}
