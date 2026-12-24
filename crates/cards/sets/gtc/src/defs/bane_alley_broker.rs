use crate::helpers::*;
use crate::ids::BANE_ALLEY_BROKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bane Alley Broker: {T}: Draw a card, then exile a card from your hand face down.
// You may look at cards exiled with this creature.
// {U}{B}, {T}: Return a card exiled with this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BANE_ALLEY_BROKER,
        "Bane Alley Broker",
        "{1}{U}{B}",
        &["Human", "Rogue"],
        0,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::card_in_hand().you_control(),
                    1,
                )
                .named("chosen"),
                Effect::ExileFaceDownWithSource(Objects::named("chosen")),
            ]),
        )
        .with_text("{T}: Draw a card, then exile a card from your hand face down."),
    )
    .with_ability(Ability::Static(StaticAbility::MayLookAt(
        ObjectFilter::card_in_exile().exiled_with_source(),
    )))
    .with_ability(
        Ability::activated(
            vec![mana("{U}{B}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::card_in_exile().exiled_with_source(),
                    1,
                )
                .named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ]),
        )
        .with_text("{U}{B}, {T}: Return a card exiled with this creature to its owner's hand."),
    )
}
