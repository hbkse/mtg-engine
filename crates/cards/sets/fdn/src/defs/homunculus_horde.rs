use crate::ids::HOMUNCULUS_HORDE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Homunculus Horde: Whenever you draw your second card each turn, create a token that's a copy of this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOMUNCULUS_HORDE,
        "Homunculus Horde",
        "{3}{U}",
        &["Homunculus"],
        2,
        2,
    )
    .with_ability(Ability::triggered(
        Trigger::draws(Who::You, Some(2)),
        vec![],
        Effect::CreateTokenCopies {
            attached_to: None,
            tapped: false,
            of: Objects::This,
            count: Amount::Fixed(1),
            extra: vec![],
            extra_subtypes: vec![],
            player: None,
            except: Default::default(),
},
    ).with_text("Whenever you draw your second card each turn, create a token that's a copy of this creature."))
}
