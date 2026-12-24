use crate::helpers::*;
use crate::ids::PRECURSOR_GOLEM;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Precursor Golem: When this creature enters, create two 3/3 colorless Golem artifact creature tokens.
// Whenever a player casts an instant or sorcery spell that targets only a single Golem, that player copies that spell for each other Golem that spell could target. Each copy targets a different one of those Golems.
pub fn card() -> CardDefinition {
    let golem = || ObjectFilter::permanent().subtype("Golem");
    CardDefinition::creature(PRECURSOR_GOLEM, "Precursor Golem", "{5}", &["Golem"], 3, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("som", token_ids::GOLEM_3_3_COLORLESS_ARTIFACT),
                2,
            ))
            .with_text("When this creature enters, create two 3/3 colorless Golem artifact creature tokens."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::casts(
                    Who::Any,
                    instant_or_sorcery_spell()
                        .with_single_target()
                        .targets_only(golem()),
                ),
                vec![],
                Effect::copy_spell_for_each_other_target(Objects::Triggering)
                    .among(golem())
                    .copied_by(PlayerRef::Triggering),
            )
            .with_text("Whenever a player casts an instant or sorcery spell that targets only a single Golem, that player copies that spell for each other Golem that spell could target. Each copy targets a different one of those Golems."),
        )
}
