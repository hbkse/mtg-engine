use crate::helpers::*;
use crate::ids::INVASION_OF_INNISTRAD_DELUGE_OF_THE_DEAD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Invasion of Innistrad: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// Flash
// When this Siege enters, target creature an opponent controls gets -13/-13 until end of turn.
// // Deluge of the Dead: When this enchantment enters, create two 2/2 black Zombie creature tokens.
// {2}{B}: Exile target card from a graveyard. If it was a creature card, create a 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_INNISTRAD_DELUGE_OF_THE_DEAD,
        "Invasion of Innistrad",
        "{2}{B}{B}",
        &["Siege"],
        5,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::pump(0, -13, -13),
        )
        .with_text("When this Siege enters, target creature an opponent controls gets -13/-13 until end of turn."),
    )
    .with_back_face(
        CardDefinition::enchantment(
            INVASION_OF_INNISTRAD_DELUGE_OF_THE_DEAD,
            "Deluge of the Dead",
            "",
        )
        .with_color_indicator(&[Color::Black])
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("mom", token_ids::ZOMBIE_2_2_BLACK),
                2,
            ))
            .with_text("When this enchantment enters, create two 2/2 black Zombie creature tokens."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}{B}")],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("exiled"),
                            filter: ObjectFilter::card_in_exile().with_type(CardType::Creature),
                        },
                        Effect::create_tokens(token("mom", token_ids::ZOMBIE_2_2_BLACK), 1),
                    ),
                ]),
            )
            .with_text("{2}{B}: Exile target card from a graveyard. If it was a creature card, create a 2/2 black Zombie creature token."),
        ),
    )
}
