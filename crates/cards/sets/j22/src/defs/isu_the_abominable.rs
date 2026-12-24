use crate::helpers::*;
use crate::ids::ISU_THE_ABOMINABLE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Isu the Abominable: You may look at the top card of your library any time.
// You may play snow lands and cast snow spells from the top of your library.
// Whenever another snow permanent you control enters, you may pay {G}, {W}, or {U}. If you do, put a +1/+1 counter on Isu.
pub fn card() -> CardDefinition {
    let mana_cost = |c: &str| ResolutionCost::Mana {
        mana: cost(c),
        life: 0,
    };
    CardDefinition::creature(ISU_THE_ABOMINABLE, "Isu the Abominable", "{3}{U}{U}", &["Yeti"], 5, 5)
        .legendary()
        .with_supertype(Supertype::Snow)
        .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
        // Rules 601.3 / 305.1: snow lands and snow spells alike.
        .with_ability(Ability::Static(StaticAbility::may_play(
            ObjectFilter::card_in_library().you_control().top_of_library().supertype(Supertype::Snow),
        )))
        .with_ability(Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().supertype(Supertype::Snow).you_control().other()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::OneOf(vec![mana_cost("{G}"), mana_cost("{W}"), mana_cost("{U}")]),
                then: Some(Box::new(plus_one_counter(Objects::This))),
                otherwise: None,
            },
        ).with_text("Whenever another snow permanent you control enters, you may pay {G}, {W}, or {U}. If you do, put a +1/+1 counter on Isu."))
}
