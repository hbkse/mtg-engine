use crate::ids::INVOKE_CALAMITY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Invoke Calamity: You may cast up to two instant and/or sorcery spells with total mana value 6 or less from your graveyard and/or hand without paying their mana costs. If those spells would be put into your graveyard, exile them instead. Exile Invoke Calamity.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INVOKE_CALAMITY, "Invoke Calamity", "{1}{R}{R}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            // Rules 608.2g / 601.2b-c: cast one at a time while this
            // resolves; their types and total mana value are the spells' as
            // cast (an Adventure, a split card's half, a modal double-faced
            // card's face), not the cards'.
            Effect::cast_any_number(
                Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                    ObjectFilter::card_in_hand().you_own(),
                    ObjectFilter::card_in_graveyard().you_own(),
                ])),
                true,
            )
            .cast_up_to(2)
            .casting_spells(ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]))
            .total_mana_value_at_most(Amount::Fixed(6)),
            Effect::exile_instead_of_graveyard(Objects::CastThisWay),
            Effect::exile(Objects::This),
        ]),
    )
}
