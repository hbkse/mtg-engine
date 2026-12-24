use crate::helpers::*;
use crate::ids::KHERU_MIND_EATER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Kheru Mind-Eater: Menace
// Whenever this creature deals combat damage to a player, that player exiles a card from their hand face down.
// You may look at cards exiled with this creature, and you may play lands and cast spells from among those cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KHERU_MIND_EATER,
        "Kheru Mind-Eater",
        "{2}{B}",
        &["Vampire"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Triggering,
                    ObjectFilter::card_in_hand().controlled_by(ControllerFilter::TriggeringPlayer),
                    1,
                )
                .named("chosen"),
                Effect::ExileFaceDownWithSource(Objects::named("chosen")),
            ]),
        )
        .with_text("Whenever this creature deals combat damage to a player, that player exiles a card from their hand face down."),
    )
    // Rules 406.3 / 607.2a: whoever controls it, while it's on the
    // battlefield.
    .with_ability(Ability::Static(StaticAbility::MayLookAt(
        ObjectFilter::card_in_exile().exiled_with_source(),
    )))
    .with_ability(Ability::Static(StaticAbility::may_play(
        ObjectFilter::card_in_exile().exiled_with_source(),
    )))
}
