use crate::helpers::*;
use crate::ids::DOROTHEA_VENGEFUL_VICTIM_DOROTHEAS_RETRIBUTION;
use crate::token_ids;
use mtg_engine_core::ability::{
    Ability, Instead, Keyword::Flying, ProposedEvent, StaticAbility, Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Dorothea, Vengeful Victim: Flying
// When Dorothea attacks or blocks, sacrifice it at end of combat.
// Disturb {1}{W}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
// // Dorothea's Retribution: Enchant creature
// Enchanted creature has "Whenever this creature attacks, create a 4/4 white Spirit creature token with flying that's tapped and attacking. Sacrifice that token at end of combat."
// If Dorothea's Retribution would be put into a graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOROTHEA_VENGEFUL_VICTIM_DOROTHEAS_RETRIBUTION,
        "Dorothea, Vengeful Victim",
        "{W}{U}",
        &["Spirit"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_attacks(),
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            vec![],
            Effect::delayed(DelayedAt::EndOfCombat, Effect::sacrifice(Objects::This)),
        )
        .with_text("When Dorothea attacks or blocks, sacrifice it at end of combat."),
    )
    .with_ability(Ability::disturb("{1}{W}{U}"))
    .with_back_face(
        CardDefinition::aura(
            DOROTHEA_VENGEFUL_VICTIM_DOROTHEAS_RETRIBUTION,
            "Dorothea's Retribution",
            "",
            ObjectFilter::creature(),
        )
        .with_color_indicator(&[Color::White, Color::Blue])
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::this_attacks(),
                    vec![],
                    Effect::seq(vec![
                        Effect::create_tokens(token("vow", token_ids::SPIRIT_4_4_WHITE), 1)
                            .tokens_tapped()
                            .named("created"),
                        Effect::PutIntoCombatAttacking(Objects::named("created")),
                        Effect::delayed(
                            DelayedAt::EndOfCombat,
                            Effect::sacrifice(Objects::named("created")),
                        ),
                    ]),
                )
                .with_text("Whenever this creature attacks, create a 4/4 white Spirit creature token with flying that's tapped and attacking. Sacrifice that token at end of combat."),
            ),
        }))
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::in_zone(FilterZone::Any).this(),
            },
            instead: Instead::Exile,
        })),
    )
}
