//! The log, and the names of objects and players in it.

use super::{EffectOrigin, GameState, ResolutionContext};
use crate::ids::{ObjectId, PlayerId};

impl GameState {
    /// Adds an entry to the game log (messages in `i18n/en/log.ftl`).
    pub(crate) fn log(&mut self, message: crate::i18n::Message) {
        self.log.push(message);
    }

    /// A stack entry as the log names it: the spell's name ("a face-down
    /// spell" for one with none, rule 708.2), or "ability of [source]".
    pub(crate) fn entry_name(&self, entry: &crate::stack::StackEntry) -> crate::i18n::Arg {
        match &entry.source {
            crate::stack::StackSource::Spell(id) => self.name_arg(*id),
            crate::stack::StackSource::Ability { source_name, .. } => crate::i18n::msg!(
                "log-ability-of",
                source = crate::mechanics::face_down::name_arg(source_name)
            )
            .into(),
        }
    }

    /// The object's name as the log shows it (`name_of`): a card's
    /// name, a face-down object's words (rule 708.2), or its id when it's unknown. A card in a hidden zone is
    /// named only to the players who know it (400.2; `Arg::HiddenName`).
    pub(crate) fn name_arg(&self, id: ObjectId) -> crate::i18n::Arg {
        if let Some(o) = self.object(id) {
            let hidden = matches!(
                o.zone,
                crate::zone::Zone::Hand(_) | crate::zone::Zone::Library(_)
            );
            return if hidden && !o.face_down && !o.card.is_token {
                let knowers = crate::visibility::knowers(self, id);
                crate::visibility::name_known_to(self, o.name_arg(), knowers, Some(id))
            } else {
                o.name_arg()
            };
        }
        self.last_known
            .get(&id)
            .map(|o| o.name_arg())
            .or_else(|| {
                // Rule 113.1c: an ability on the stack, or one that was.
                let ability = self.ability_known(id)?;
                Some(self.entry_name(ability))
            })
            .unwrap_or_else(|| crate::i18n::Arg::Text(format!("{id}")))
    }

    /// A player's name, as the log shows it (data, shown as it is).
    pub(crate) fn player_arg(&self, p: PlayerId) -> crate::i18n::Arg {
        crate::engine::log::player(self, p)
    }

    /// The spell or ability whose instructions `ctx` follows, as the origin
    /// of what it creates: the one resolving, or an effect followed in the
    /// middle of that, or of no resolution at all (rule 614.1a: "exile it
    /// instead. When you do, ...").
    pub(crate) fn origin_in(&self, ctx: &ResolutionContext) -> EffectOrigin {
        let resolving = self.resolving.as_ref();
        if let Some(by) = &ctx.created_by {
            return by.origin.clone();
        }
        resolving
            .filter(|r| r.source == ctx.source)
            .and_then(|_| self.resolving_origin())
            .unwrap_or_else(|| self.origin_of(ctx.source, ctx.text.clone()))
    }

    /// The spell or ability resolving now, as the origin of what it
    /// creates (`EffectOrigin`); `None` outside a resolution.
    pub(crate) fn resolving_origin(&self) -> Option<EffectOrigin> {
        let r = self.resolving.as_ref()?;
        // What a delayed or reflexive ability creates is in the words of
        // what created it.
        if let Some(by) = &r.created_by {
            return Some(by.origin.clone());
        }
        Some(self.origin_of(r.source, r.text.clone()))
    }

    /// The object `id`, as it is or last existed, as the origin of what an
    /// ability of it with this text creates (`None`: the card itself does).
    pub(crate) fn origin_of(&self, id: ObjectId, text: Option<String>) -> EffectOrigin {
        let o = self
            .object(id)
            .or_else(|| self.last_known.get(&id).map(|o| &**o));
        EffectOrigin {
            source: id,
            name: o.map_or_else(|| self.name_of(id), |o| o.display_name().to_string()),
            oracle_id: o.and_then(|o| o.card.oracle_id.clone()),
            text,
        }
    }

    /// The object's name, or (rule 113.7a) its name as it last existed if
    /// it's gone ("sacrifice it. When you do, ...": the reflexive ability's
    /// source).
    pub(crate) fn name_of(&self, id: ObjectId) -> String {
        self.object(id)
            .or_else(|| self.last_known.get(&id).map(|o| &**o))
            .map(|o| o.display_name().to_string())
            .unwrap_or_else(|| format!("{id}"))
    }
}
