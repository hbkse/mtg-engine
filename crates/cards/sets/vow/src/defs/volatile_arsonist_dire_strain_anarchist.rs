use crate::ids::VOLATILE_ARSONIST_DIRE_STRAIN_ANARCHIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Volatile Arsonist: Menace, haste
// Whenever this creature attacks, it deals 1 damage to each of up to one target creature, up to one target player, and/or up to one target planeswalker.
// Daybound
// // Dire-Strain Anarchist: Menace, haste
// Whenever this creature attacks, it deals 2 damage to each of up to one target creature, up to one target player, and/or up to one target planeswalker.
// Nightbound
pub fn card() -> CardDefinition {
    CardDefinition::creature(VOLATILE_ARSONIST_DIRE_STRAIN_ANARCHIST, "Volatile Arsonist", "{3}{R}{R}", &["Human", "Werewolf"], 4, 4)
    .with_keywords(&[Keyword::Menace, Keyword::Haste])
    .with_ability(Ability::triggered(
        Trigger::this_attacks(),
        vec![TargetSpec::creature().optional(), TargetSpec::player().optional().separate_word(), TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Planeswalker)).optional().separate_word()],
        Effect::DealDamage { from: Objects::This, to: DamageTo::EachTarget, amount: Amount::Fixed(1) },
    )
    .with_text("Whenever this creature attacks, it deals 1 damage to each of up to one target creature, up to one target player, and/or up to one target planeswalker."))
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(VOLATILE_ARSONIST_DIRE_STRAIN_ANARCHIST, "Dire-Strain Anarchist", "", &["Werewolf"], 5, 5)
        .with_color_indicator(&[Color::Red])
        .with_keywords(&[Keyword::Menace, Keyword::Haste])
        .with_ability(Ability::triggered(
        Trigger::this_attacks(),
        vec![TargetSpec::creature().optional(), TargetSpec::player().optional().separate_word(), TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Planeswalker)).optional().separate_word()],
        Effect::DealDamage { from: Objects::This, to: DamageTo::EachTarget, amount: Amount::Fixed(2) },
    )
    .with_text("Whenever this creature attacks, it deals 2 damage to each of up to one target creature, up to one target player, and/or up to one target planeswalker."))
        .with_ability(Ability::nightbound())
    )
}
