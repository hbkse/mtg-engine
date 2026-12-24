use crate::helpers::*;
use crate::ids::JOO_DEE_ONE_OF_MANY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Joo Dee, One of Many: {B}, {T}: Surveil 1. Create a token that's a copy of this creature, then sacrifice an artifact or creature. Activate only as a sorcery. (To surveil 1, look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JOO_DEE_ONE_OF_MANY,
        "Joo Dee, One of Many",
        "{1}{B}",
        &["Human", "Advisor"],
        2,
        2,
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{B}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::surveil(1),
                Effect::CreateTokenCopies {
                    attached_to: None,
                    of: Objects::This,
                    count: 1.into(),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: Default::default(),
                    tapped: false,
},
                Effect::PlayerSacrifices {
                    player: PlayerRef::Controller,
                    filter: artifact_or_creature().you_control(),
                    count: 1.into(),
                },
            ]),
        )
        .with_text("{B}, {T}: Surveil 1. Create a token that's a copy of this creature, then sacrifice an artifact or creature. Activate only as a sorcery."),
    )
}
