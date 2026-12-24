use crate::helpers::*;
use crate::ids::UMARA_WIZARD_UMARA_SKYFALLS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Umara Wizard: Whenever you cast an instant, sorcery, or Wizard spell, this creature gains flying until end of turn.
// // Umara Skyfalls: This land enters tapped.
// {T}: Add {U}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(UMARA_WIZARD_UMARA_SKYFALLS, "Umara Wizard", "{4}{U}", &["Merfolk", "Wizard"], 4, 3)
        .with_ability(
            Ability::triggered(
                Trigger::casts(
                    Who::You,
                    ObjectFilter::spell().any_of(vec![
                        instant_or_sorcery_spell(),
                        ObjectFilter::spell().subtype("Wizard"),
                    ]),
                ),
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Flying),
            )
            .with_text("Whenever you cast an instant, sorcery, or Wizard spell, this creature gains flying until end of turn."),
        )
    .with_modal_back_face(
            CardDefinition::land(UMARA_WIZARD_UMARA_SKYFALLS, "Umara Skyfalls")
                .with_ability(Ability::enters_tapped())
                .with_ability(Ability::tap_for_mana(ManaType::Blue)),
        )
}
