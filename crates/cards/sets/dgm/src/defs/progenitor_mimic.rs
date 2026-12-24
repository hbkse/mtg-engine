use crate::ids::PROGENITOR_MIMIC;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Progenitor Mimic: You may have this creature enter as a copy of any creature on the battlefield, except it has "At the beginning of your upkeep, if this creature isn't a token, create a token that's a copy of this creature."
pub fn card() -> CardDefinition {
    CardDefinition::creature(PROGENITOR_MIMIC, "Progenitor Mimic", "{4}{G}{U}", &["Shapeshifter"], 0, 0).with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature(),
        except: CopyExceptions {
            add_abilities: vec![
                Ability::triggered_if(
                    Trigger::your_upkeep(),
                    Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::creature().token(false),
                    },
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
                )
                .with_text("At the beginning of your upkeep, if this creature isn't a token, create a token that's a copy of this creature."),
            ],
            ..Default::default()
        },
        then: None,
    }))
}
