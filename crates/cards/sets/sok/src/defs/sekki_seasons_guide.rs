use crate::helpers::*;
use crate::ids::SEKKI_SEASONS_GUIDE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::PreventionAmount;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Sekki, Seasons' Guide: Sekki enters with eight +1/+1 counters on it.
// If damage would be dealt to Sekki, prevent that damage, remove that many +1/+1 counters from Sekki, and create that many 1/1 colorless Spirit creature tokens.
// Sacrifice eight Spirits: Return this card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEKKI_SEASONS_GUIDE,
        "Sekki, Seasons' Guide",
        "{5}{G}{G}{G}",
        &["Spirit"],
        0,
        0,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(8),
        condition: None,
    }))
    // Rules 615.1a / 615.5: "that many" is the damage prevented.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::attached_self()),
        to_player: None,
        from: None,
        amount: PreventionAmount::All,
        then: Some(Box::new(Effect::seq(vec![
            Effect::RemoveCounters {
                from: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::EventAmount,
            },
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("sok", token_ids::SPIRIT_1_1_COLORLESS),
                Amount::EventAmount,
            ),
        ]))),
    }))
    .with_ability(
        from_graveyard(
            vec![Cost::sacrifice_permanents(
                ObjectFilter::permanent().subtype("Spirit").you_control(),
                8,
                vec![],
            )],
            vec![],
            Effect::put_onto_battlefield(Objects::This),
            false,
        )
        .with_text(
            "Sacrifice eight Spirits: Return this card from your graveyard to the battlefield.",
        ),
    )
}
