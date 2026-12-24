use crate::helpers::*;
use crate::ids::THE_NOTARY_HOBBITS;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// The Notary Hobbits: When The Notary Hobbits enter, if they're not a token, create two tokens that are copies of them, except the tokens aren't legendary.
// {T}: Add {C} for each Halfling you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_NOTARY_HOBBITS,
        "The Notary Hobbits",
        "{3}{G}{G}",
        &["Halfling", "Advisor"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().token(false),
            },
            vec![],
            Effect::CreateTokenCopies {
                attached_to: None,
                tapped: false,
                of: Objects::This,
                count: Amount::Fixed(2),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: CopyExceptions {
                    not_legendary: true,
                    ..Default::default()
                },
},
        )
        .with_text("When The Notary Hobbits enter, if they're not a token, create two tokens that are copies of them, except the tokens aren't legendary."),
    )
    .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Per {
        mana: ManaType::Colorless,
        filter: ObjectFilter::permanent().subtype("Halfling").you_control(),
    })))
}
