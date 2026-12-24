use crate::helpers::*;
use crate::ids::OPAL_EYE_KONDAS_YOJIMBO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageShield;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Opal-Eye, Konda's Yojimbo: Defender (This creature can't attack.)
// Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
// {T}: The next time a source of your choice would deal damage this turn, that damage is dealt to Opal-Eye instead.
// {1}{W}: Prevent the next 1 damage that would be dealt to Opal-Eye this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OPAL_EYE_KONDAS_YOJIMBO, "Opal-Eye, Konda's Yojimbo", "{1}{W}{W}", &["Fox", "Samurai"], 1, 4)
.legendary()
.with_keywords(&[Keyword::Defender])
.with_ability(Ability::bushido(1))
.with_ability(Ability::activated(vec![Cost::Tap], vec![], DamageShield { any_recipient: true, ..DamageShield::to(DamageTo::Several(vec![])) }.next_time().redirect_to(DamageTo::Each(ObjectFilter::attached_self())).from_chosen_source(ObjectFilter::in_zone(FilterZone::Any))).with_text("{T}: The next time a source of your choice would deal damage this turn, that damage is dealt to Opal-Eye instead."))
.with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![],
            DamageShield::to(DamageTo::Each(ObjectFilter::attached_self()))
                .next(Amount::Fixed(1))
                .effect(),
        )
        .with_text("{1}{W}: Prevent the next 1 damage that would be dealt to Opal-Eye this turn."),
    )
}
