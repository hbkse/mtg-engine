use crate::helpers::*;
use crate::ids::NALIA_DEARNISE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Nalia de'Arnise: You may look at the top card of your library any time.
// You may cast Cleric, Rogue, Warrior, and Wizard spells from the top of your library.
// At the beginning of combat on your turn, if you have a full party, put a +1/+1 counter on each creature you control and those creatures gain deathtouch until end of turn.
pub fn card() -> CardDefinition {
    let class_cards = ["Cleric", "Rogue", "Warrior", "Wizard"]
        .map(|class| ObjectFilter::card_in_library().subtype(class))
        .to_vec();
    CardDefinition::creature(NALIA_DEARNISE, "Nalia de'Arnise", "{1}{W}{B}", &["Human", "Rogue"], 3, 3)
        .legendary()
        .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            filter: ObjectFilter::card_in_library()
                .you_control()
                .any_of(class_cards)
                .top_of_library(),
            cast_only: true,
            free: false,
            once_per_type: false,
            condition: None,
            additional_costs: vec![],
            life_for_mana_value: false,
            exiled_instead_of_graveyard: false,
        }))
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                full_party(),
                vec![],
                Effect::seq(vec![
                    Effect::call("yours", Objects::Matching(creatures_you_control())),
                    plus_one_counter(Objects::named("yours")),
                    Effect::gain_keyword(Objects::named("yours"), Keyword::Deathtouch),
                ]),
            )
            .with_text("At the beginning of combat on your turn, if you have a full party, put a +1/+1 counter on each creature you control and those creatures gain deathtouch until end of turn."),
        )
}
