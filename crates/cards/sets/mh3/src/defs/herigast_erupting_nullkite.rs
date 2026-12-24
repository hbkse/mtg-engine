use crate::ids::HERIGAST_ERUPTING_NULLKITE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Herigast, Erupting Nullkite: Emerge {6}{R}{R} (You may cast this spell by sacrificing a creature and paying the emerge cost reduced by that creature's mana value.)
// When you cast this spell, you may exile your hand. If you do, draw three cards.
// Flying
// Each creature spell you cast has emerge. The emerge cost is equal to its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERIGAST_ERUPTING_NULLKITE,
        "Herigast, Erupting Nullkite",
        "{9}",
        &["Eldrazi", "Dragon"],
        6,
        6,
    )
    .legendary()
    .with_ability(Ability::emerge("{6}{R}{R}"))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            // An empty hand may be exiled too.
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::Matching(ObjectFilter::card_in_hand().you_own())),
                    Effect::draw(3),
                ])),
            },
        )
        .with_text(
            "When you cast this spell, you may exile your hand. If you do, draw three cards.",
        ),
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell().with_type(CardType::Creature),
        ability: Box::new(Ability::emerge_its_mana_cost()),
    }))
}
