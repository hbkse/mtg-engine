use crate::helpers::*;
use crate::ids::GOLEM_ARTISAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Golem Artisan: {2}: Target artifact creature gets +1/+1 until end of turn.
// {2}: Target artifact creature gains your choice of flying, trample, or haste until end of turn.
pub fn card() -> CardDefinition {
    let artifact_creature = || {
        TargetSpec::object(ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])))
    };
    CardDefinition::creature(GOLEM_ARTISAN, "Golem Artisan", "{5}", &["Golem"], 3, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{2}")],
                vec![artifact_creature()],
                Effect::pump(0, 1, 1),
            )
            .with_text("{2}: Target artifact creature gets +1/+1 until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}")],
                vec![artifact_creature()],
                // Rule 608.2d: the choice is made as it resolves.
                Effect::ChoiceOf(vec![
                    Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                ]),
            )
            .with_text("{2}: Target artifact creature gains your choice of flying, trample, or haste until end of turn."),
        )
}
