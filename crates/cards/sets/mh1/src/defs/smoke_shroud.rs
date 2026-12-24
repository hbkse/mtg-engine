use crate::ids::SMOKE_SHROUD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Smoke Shroud: Enchant creature
// Enchanted creature gets +1/+1 and has flying.
// When a Ninja you control enters, you may return this card from your graveyard to the battlefield attached to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(SMOKE_SHROUD, "Smoke Shroud", "{1}{U}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
        .with_ability(
            Ability::triggered_from_graveyard(
                Trigger::enters(ObjectFilter::permanent().subtype("Ninja").you_control()),
                None,
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::PutOntoBattlefield {
                        what: Objects::This,
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: Some(Objects::Triggering),
                    }),
                },
            )
            .with_text("When a Ninja you control enters, you may return this card from your graveyard to the battlefield attached to that creature."),
        )
}
