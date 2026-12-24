use crate::helpers::*;
use crate::ids::POSTMORTEM_PROFESSOR;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Postmortem Professor: This creature can't block.
// Whenever this creature attacks, each opponent loses 1 life and you gain 1 life.
// {1}{B}, Exile an instant or sorcery card from your graveyard: Return this card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(POSTMORTEM_PROFESSOR, "Postmortem Professor", "{1}{B}", &["Zombie", "Warlock"], 2, 2)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        }))
        .with_ability(
            Ability::when_attacks(drain(1))
                .with_text("Whenever this creature attacks, each opponent loses 1 life and you gain 1 life."),
        )
        .with_ability(
            Ability::Activated(ActivatedAbility {
                from_graveyard: true,
                ..ActivatedAbility::new(
                    vec![
                        mana("{1}{B}"),
                        Cost::ExileMatching(instant_or_sorcery_in_your_graveyard()),
                    ],
                    vec![],
                    Effect::PutOntoBattlefield {
                        what: Objects::This,
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    },
                )
            })
            .with_text("{1}{B}, Exile an instant or sorcery card from your graveyard: Return this card from your graveyard to the battlefield."),
        )
}
