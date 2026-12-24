use crate::ids::HYDROELECTRIC_SPECIMEN_HYDROELECTRIC_LABORATORY;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword::Flash, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetFilter, TargetSpec};

// Hydroelectric Specimen: Flash
// When this creature enters, you may change the target of target instant or sorcery spell with a single target to this creature.
// // Hydroelectric Laboratory: As this land enters, you may pay 3 life. If you don't, it enters tapped.
// {T}: Add {U}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HYDROELECTRIC_SPECIMEN_HYDROELECTRIC_LABORATORY,
        "Hydroelectric Specimen",
        "{2}{U}",
        &["Weird"],
        1,
        4,
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::spell()
                    .any_type(&[Instant, Sorcery])
                    .with_single_target(),
            )],
            // Rule 115.7a: only if this creature is a legal target for it,
            // still on the battlefield. Named first, as the new target is
            // judged for that spell, whose "this" is the spell.
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::call("this", Objects::Matching(ObjectFilter::attached_self())),
                    Effect::change_target_to(
                        0,
                        TargetFilter::Object(
                            ObjectFilter::permanent().among(Objects::named("this")),
                        ),
                    ),
                ])),
            },
        )
        .with_text("When this creature enters, you may change the target of target instant or sorcery spell with a single target to this creature."),
    )
    .with_modal_back_face(
        CardDefinition::land(HYDROELECTRIC_SPECIMEN_HYDROELECTRIC_LABORATORY, "Hydroelectric Laboratory")
            .with_ability(Ability::as_enters_choose(
                EnterChoiceKind::PayLifeOrEnterTapped(3),
            ))
            .with_ability(Ability::tap_for_mana(ManaType::Blue)),
    )
}
