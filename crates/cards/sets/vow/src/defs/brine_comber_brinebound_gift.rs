use crate::helpers::*;
use crate::ids::BRINE_COMBER_BRINEBOUND_GIFT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Brine Comber: Whenever this creature enters or becomes the target of an Aura spell, create a 1/1 white Spirit creature token with flying.
// Disturb {W}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
// // Brinebound Gift: Enchant creature
// Whenever this Aura enters or enchanted creature becomes the target of an Aura spell, create a 1/1 white Spirit creature token with flying.
// If this Aura would be put into a graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    let spirit = || Effect::create_tokens(token("vow", token_ids::SPIRIT_1_1_WHITE_FLYING), 1);
    let targeted_by_aura = |what: ObjectFilter| {
        Trigger::On(
            EventFilter::new(EventKind::Targeted)
                .object(what)
                .source(ObjectFilter::spell().subtype("Aura")),
        )
    };
    CardDefinition::creature(
        BRINE_COMBER_BRINEBOUND_GIFT,
        "Brine Comber",
        "{1}{W}{U}",
        &["Spirit"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                targeted_by_aura(ObjectFilter::attached_self()),
            ]),
            vec![],
            spirit(),
        )
        .with_text("Whenever this creature enters or becomes the target of an Aura spell, create a 1/1 white Spirit creature token with flying."),
    )
    .with_ability(Ability::disturb("{W}{U}"))
    .with_back_face(
        CardDefinition::aura(
            BRINE_COMBER_BRINEBOUND_GIFT,
            "Brinebound Gift",
            "",
            ObjectFilter::creature(),
        )
        .with_color_indicator(&[Color::White, Color::Blue])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_enters(),
                    targeted_by_aura(ObjectFilter::attached()),
                ]),
                vec![],
                spirit(),
            )
            .with_text("Whenever this Aura enters or enchanted creature becomes the target of an Aura spell, create a 1/1 white Spirit creature token with flying."),
        )
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::in_zone(FilterZone::Any).this(),
            },
            instead: Instead::Exile,
        })),
    )
}
