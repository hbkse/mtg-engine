use crate::helpers::*;
use crate::ids::GRAFTED_BUTCHER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Grafted Butcher: When this creature enters, Phyrexians you control gain menace until end of turn.
// Other Phyrexians you control get +1/+1.
// {3}{B}, Sacrifice an artifact or creature: Return this card from your graveyard to the battlefield. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let phyrexians = || ObjectFilter::permanent().subtype("Phyrexian").you_control();
    CardDefinition::creature(
        GRAFTED_BUTCHER,
        "Grafted Butcher",
        "{1}{B}",
        &["Phyrexian", "Samurai"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::until_end_of_turn(
            mtg_engine_core::effect::Objects::Matching(phyrexians()),
            ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(Keyword::Menace))),
        ))
        .with_text("When this creature enters, Phyrexians you control gain menace until end of turn."),
    )
    .with_ability(Ability::anthem(phyrexians().other(), 1, 1))
    .with_ability(
        from_graveyard(
            vec![
                mana("{3}{B}"),
                Cost::SacrificeMatching(artifact_or_creature().you_control()),
            ],
            vec![],
            Effect::PutOntoBattlefield {
                what: mtg_engine_core::effect::Objects::This,
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
            true,
        )
        .with_text("{3}{B}, Sacrifice an artifact or creature: Return this card from your graveyard to the battlefield. Activate only as a sorcery."),
    )
}
